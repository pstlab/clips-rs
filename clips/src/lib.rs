//! # CLIPS - A Safe Rust Wrapper for the CLIPS Expert System
//!
//! This crate provides a safe, idiomatic Rust interface to the [CLIPS](https://clipsrules.net)
//! inference engine. CLIPS (C Language Integrated Production System) is a tool for building
//! expert systems and knowledge-based applications using rule-based reasoning.
//!
//! ## Overview
//!
//! CLIPS is a powerful expert system shell that allows you to:
//! - Define facts and rules using a Lisp-like syntax
//! - Build dynamic knowledge bases
//! - Execute inference engines to draw conclusions
//! - Integrate rule-based reasoning into Rust applications
//!
//! This crate wraps the low-level C API (`clips-sys`) with safe abstractions that handle
//! memory management, string conversions, lifetime borrowing, and error handling automatically.
//!
//! ## Core Components
//!
//! - [`Environment`] - The main interface to a CLIPS inference engine instance
//! - [`FactBuilder`] - Constructs and asserts facts following the builder pattern
//! - [`FactModifier`] - Modifies slot values of an existing fact
//! - [`Fact`] - Represents a retained handle to a fact in the knowledge base
//! - [`MultifieldBuilder`] - Builds ordered collections of values
//! - [`Multifield`] - Represents a retained collection of values
//! - [`ClipsValue`] - An enum representing CLIPS value types
//! - [`UdfEnv`] - Non-owning environment view passed to user-defined functions
//! - [`UDFContext`] - Context for user-defined functions to read arguments
//! - [`Type`] - Bitmask specification for UDF argument and return types
//! - [`ClipsError`] - Error types that can occur during operations
//!
//! ## Quick Start
//!
//! ### Creating an Environment
//!
//! ```
//! use clips::Environment;
//!
//! let mut env = Environment::new().unwrap();
//! ```
//!
//! ### Loading CLIPS Code
//!
//! You can load CLIPS constructs (templates, rules, facts) from strings or files:
//!
//! ```
//! # use clips::Environment;
//! # let mut env = Environment::new().unwrap();
//! // Load from a string
//! env.load_from_str("(deftemplate person (slot name) (slot age))").unwrap();
//!
//! // Or load from a file
//! // env.load("knowledge.clp").unwrap();
//! ```
//!
//! ### Working with Facts
//!
//! Facts are instances of templates. Use [`FactBuilder`] to populate slots and assert the fact:
//!
//! ```
//! # use clips::Environment;
//! # let mut env = Environment::new().unwrap();
//! # env.load_from_str("(deftemplate person (slot name) (slot age))").unwrap();
//! let fact = env.fact_builder("person").unwrap()
//!     .put_symbol("name", "Alice").unwrap()
//!     .put_int("age", 30).unwrap()
//!     .assert().unwrap();
//! ```
//!
//! ### Modifying and Retracting Facts
//!
//! Use [`FactModifier`] to update slot values of an existing fact, or [`Environment::retract_fact`]
//! to remove it from the knowledge base:
//!
//! ```
//! # use clips::Environment;
//! # let mut env = Environment::new().unwrap();
//! # env.load_from_str("(deftemplate person (slot name) (slot age))").unwrap();
//! # let fact = env.fact_builder("person").unwrap()
//! #     .put_symbol("name", "Alice").unwrap()
//! #     .put_int("age", 30).unwrap()
//! #     .assert().unwrap();
//! let updated = env.fact_modifier(&fact).unwrap()
//!     .put_int("age", 31).unwrap()
//!     .modify().unwrap();
//!
//! env.retract_fact(updated).unwrap();
//! ```
//!
//! ### Running the Inference Engine
//!
//! ```
//! # use clips::Environment;
//! # let mut env = Environment::new().unwrap();
//! # env.load_from_str("(deffacts startup (initial-fact))").unwrap();
//! env.reset();
//! let rule_count = env.run(-1);  // Run all rules (-1 = unlimited)
//! println!("Fired {} rules", rule_count);
//! ```
//!
//! ### User-Defined Functions (UDFs)
//!
//! Register Rust closures to be callable from CLIPS rules:
//!
//! ```
//! # use clips::{Environment, Type, ClipsValue};
//! # let mut env = Environment::new().unwrap();
//! env.add_udf(
//!     "double",
//!     vec![Type::INTEGER | Type::VOID],
//!     1,
//!     1,
//!     vec![vec![Type::INTEGER]],
//!     |_env, ctx| {
//!         if let Some(ClipsValue::Integer(n)) = ctx.get_next_argument(Type::INTEGER) {
//!             ClipsValue::Integer(n * 2)
//!         } else {
//!             ClipsValue::Void()
//!         }
//!     },
//! ).unwrap();
//!
//! env.load_from_str("(defrule test_rule => (printout t (double 21)))").unwrap();
//! ```
//!
//! ### Working with Multifields
//!
//! Multifields are ordered collections that can hold mixed types:
//!
//! ```
//! # use clips::Environment;
//! # let mut env = Environment::new().unwrap();
//! let mf = env.multifield_builder(3).unwrap()
//!     .put_int(42)
//!     .put_symbol("test").unwrap()
//!     .put_float(2.15)
//!     .create();
//!
//! println!("Multifield length: {}", mf.len());
//! ```
//!
//! ## Value Types
//!
//! CLIPS supports several primitive types, mirrored by [`ClipsValue`]:
//!
//! - **Symbol**: Unquoted atoms (e.g., `red`, `john`)
//! - **String**: Quoted text (e.g., `"hello world"`)
//! - **Integer**: 64-bit signed integers
//! - **Float**: 64-bit floating-point numbers
//! - **Multifield**: Ordered collections of values
//! - **Void**: No return value or empty result
//!
//! ## Memory Management & Lifetimes
//!
//! This crate manages CLIPS resources automatically:
//!
//! - **`Environment`, `Fact`, and `Multifield`**: Share an internal reference-counted handle to the
//!   underlying CLIPS environment. Dropping a `Fact` or `Multifield` releases its CLIPS reference
//!   count (`ReleaseFact` / `ReleaseMultifield`), while `DestroyEnvironment` runs only after all
//!   handles have been dropped. Note that dropping a `Fact` does **not** retract it from the
//!   knowledge base; call [`Environment::retract_fact`] to retract it explicitly.
//! - **Builders (`FactBuilder`, `FactModifier`, `MultifieldBuilder`)**: Borrow the environment
//!   mutably (`'env`) so they cannot outlive it or overlap with other environment mutations, and
//!   automatically dispose of their C builder structures when dropped.
//!
//! ## Thread Safety
//!
//! CLIPS environments are single-threaded (`!Send` and `!Sync`). Each thread must create and use
//! its own [`Environment`] instance, coordinating across threads via message passing if needed.
//!
//! ## Limitations and Considerations
//!
//! - Strings passed to CLIPS must not contain interior NUL bytes (`\0`), or [`ClipsError::InvalidString`] is returned.
//! - File paths passed to [`Environment::load`] must be valid UTF-8, or [`ClipsError::InvalidPath`] is returned.
//! - CLIPS symbols and construct names are case-sensitive unless configured otherwise in CLIPS.
//! - Type checking for UDFs happens at the CLIPS level; ensure your Rust closure handles all declared argument types.
//!
//! ## Complete Example
//!
//! ```
//! use clips::Environment;
//!
//! fn main() -> Result<(), clips::ClipsError> {
//!     let mut env = Environment::new()?;
//!
//!     // Define a template for animals
//!     env.load_from_str(
//!         "(deftemplate animal (slot species) (slot legs) (slot flies))"
//!     )?;
//!
//!     // Define a rule for classification
//!     env.load_from_str(
//!         "(defrule classify-bird
//!             (animal (species ?name) (legs 2) (flies yes))
//!             =>
//!             (printout t ?name \" is a bird\" crlf))"
//!     )?;
//!
//!     // Assert a fact
//!     env.fact_builder("animal")?
//!         .put_symbol("species", "sparrow")?
//!         .put_int("legs", 2)?
//!         .put_symbol("flies", "yes")?
//!         .assert()?;
//!
//!     // Run the inference engine
//!     env.run(-1);
//!
//!     Ok(())
//! }
//! ```

use clips_sys::clips;
pub use fact::{Fact, FactBuilder, FactModifier};
use std::{
    error,
    ffi::{self, CString, c_char},
    fmt,
    path::Path,
    rc::Rc,
};
pub use udf::{Type, UDFContext, UdfEnv};
pub use value::{ClipsValue, Multifield, MultifieldBuilder};

mod fact;
mod udf;
mod value;

/// Operations on facts and multifields shared by [`Environment`] and [`UdfEnv`].
pub trait Env {
    fn fact_builder(&mut self, template_name: impl AsRef<str>) -> Result<FactBuilder<'_>, ClipsError>;
    fn fact_modifier(&mut self, fact: &Fact) -> Result<FactModifier<'_>, ClipsError>;
    fn multifield_builder(&mut self, size: usize) -> Result<MultifieldBuilder<'_>, ClipsError>;
    fn retract_fact(&mut self, fact: Fact) -> Result<(), ClipsError>;
}

#[derive(Debug)]
struct EnvironmentInner {
    raw: *mut clips::Environment,
    udfs: std::cell::RefCell<Vec<*mut udf::UdfData>>,
}

impl EnvironmentInner {
    fn new() -> Result<Self, ClipsError> {
        let raw = unsafe { clips::CreateEnvironment() };
        if raw.is_null() { Err(ClipsError::CreateEnvironment) } else { Ok(Self { raw, udfs: std::cell::RefCell::new(Vec::new()) }) }
    }

    pub(crate) fn multifield_builder<'a>(self: &Rc<Self>, size: usize) -> Result<MultifieldBuilder<'a>, ClipsError> {
        let raw = unsafe { clips::CreateMultifieldBuilder(self.raw, size) };
        if raw.is_null() { Err(ClipsError::MultifieldBuilder(size)) } else { Ok(MultifieldBuilder::new(Rc::clone(self), raw)) }
    }
}
impl Drop for EnvironmentInner {
    fn drop(&mut self) {
        unsafe { clips::DestroyEnvironment(self.raw) };
        for ptr in self.udfs.borrow_mut().drain(..) {
            unsafe { drop(Box::from_raw(ptr)) };
        }
    }
}

/// Represents a CLIPS environment, managing the underlying CLIPS instance and its resources.
#[derive(Debug)]
pub struct Environment {
    inner: Rc<EnvironmentInner>,
}

impl Environment {
    /// Creates a new CLIPS environment.
    ///
    /// # Errors
    ///
    /// Returns `ClipsError::CreateEnvironment` if the environment cannot be created.
    pub fn new() -> Result<Self, ClipsError> {
        Ok(Self { inner: Rc::new(EnvironmentInner::new()?) })
    }

    /// Creates a [`FactBuilder`] for the specified `deftemplate`.
    ///
    /// # Arguments
    ///
    /// * `template_name` - The name of the `deftemplate` for which to create a fact builder.
    ///
    /// # Errors
    ///
    /// * Returns [`ClipsError::InvalidString`] if `template_name` contains an interior NUL byte.
    /// * Returns [`ClipsError::DeftemplateNotFound`] if the `deftemplate` does not exist in the environment.
    ///
    /// # Example
    ///
    /// ```
    /// # use clips::Environment;
    /// # let mut env = Environment::new().unwrap();
    /// env.load_from_str("(deftemplate person (slot name) (slot age))").unwrap();
    ///
    /// let fact = env
    ///     .fact_builder("person").unwrap()
    ///     .put_symbol("name", "Alice").unwrap()
    ///     .put_int("age", 30).unwrap()
    ///     .assert().unwrap();
    /// ```
    pub fn fact_builder<'env>(&'env mut self, template_name: impl AsRef<str>) -> Result<FactBuilder<'env>, ClipsError> {
        let template_name = template_name.as_ref();
        let template_name_cstr = CString::new(template_name)?;
        let raw = unsafe { clips::CreateFactBuilder(self.inner.raw, template_name_cstr.as_ptr()) };
        if raw.is_null() { Err(ClipsError::DeftemplateNotFound(template_name.to_owned())) } else { Ok(FactBuilder::new(self.inner.clone(), raw)) }
    }

    /// Creates a [`FactModifier`] to update slot values of an existing [`Fact`].
    ///
    /// # Arguments
    ///
    /// * `fact` - The fact to modify.
    ///
    /// # Errors
    ///
    /// * Returns [`ClipsError::EnvironmentMismatch`] if `fact` belongs to a different [`Environment`].
    /// * Returns [`ClipsError::FactModifier`] if the modifier cannot be created (for example, if `fact` has already been retracted).
    ///
    /// # Example
    ///
    /// ```
    /// # use clips::Environment;
    /// # let mut env = Environment::new().unwrap();
    /// env.load_from_str("(deftemplate person (slot name) (slot age))").unwrap();
    ///
    /// let fact = env
    ///     .fact_builder("person").unwrap()
    ///     .put_symbol("name", "Alice").unwrap()
    ///     .put_int("age", 30).unwrap()
    ///     .assert().unwrap();
    ///
    /// let updated = env
    ///     .fact_modifier(&fact).unwrap()
    ///     .put_int("age", 31).unwrap()
    ///     .modify().unwrap();
    /// ```
    pub fn fact_modifier<'env>(&'env mut self, fact: &Fact) -> Result<FactModifier<'env>, ClipsError> {
        if !Rc::ptr_eq(&self.inner, &fact.env) {
            return Err(ClipsError::EnvironmentMismatch);
        }
        let raw = unsafe { clips::CreateFactModifier(self.inner.raw, fact.raw) };
        if raw.is_null() { Err(ClipsError::FactModifier) } else { Ok(FactModifier::new(self.inner.clone(), raw)) }
    }

    /// Creates a [`MultifieldBuilder`] with the specified initial capacity.
    ///
    /// # Arguments
    ///
    /// * `size` - The initial capacity of the multifield.
    ///
    /// # Errors
    ///
    /// * Returns [`ClipsError::MultifieldBuilder`] if the multifield builder cannot be created.
    ///
    /// # Example
    ///
    /// ```
    /// # use clips::{Environment, Type, ClipsValue};
    /// # let mut env = Environment::new().unwrap();
    /// env.add_udf("build_mf", vec![Type::VOID], 0, 0, vec![], |env, _ctx| {
    ///     let mf = env
    ///         .multifield_builder(2).unwrap()
    ///         .put_int(1)
    ///         .put_symbol("two").unwrap()
    ///         .create();
    ///     assert_eq!(mf.len(), 2);
    ///     ClipsValue::Void()
    /// }).unwrap();
    /// ```
    pub fn multifield_builder<'env>(&'env mut self, size: usize) -> Result<MultifieldBuilder<'env>, ClipsError> {
        self.inner.multifield_builder(size)
    }

    /// Retracts a [`Fact`] from the environment.
    ///
    /// # Arguments
    ///
    /// * `fact` - The fact to retract.
    ///
    /// # Errors
    ///
    /// * Returns [`ClipsError::EnvironmentMismatch`] if `fact` belongs to a different [`Environment`].
    /// * Returns [`ClipsError::RetractFact`] if the fact cannot be retracted.
    ///
    /// # Example
    ///
    /// ```
    /// # use clips::{Environment, Type, ClipsValue};
    /// # let mut env = Environment::new().unwrap();
    /// env.load_from_str("(deftemplate item (slot id))").unwrap();
    ///
    /// env.add_udf("create_and_retract", vec![Type::VOID], 0, 0, vec![], |env, _ctx| {
    ///     let fact = env
    ///         .fact_builder("item").unwrap()
    ///         .put_int("id", 1).unwrap()
    ///         .assert().unwrap();
    ///
    ///     env.retract_fact(fact).unwrap();
    ///     ClipsValue::Void()
    /// }).unwrap();
    /// ```
    pub fn retract_fact(&mut self, fact: Fact) -> Result<(), ClipsError> {
        if !Rc::ptr_eq(&self.inner, &fact.env) {
            return Err(ClipsError::EnvironmentMismatch);
        }
        let retract_error = unsafe { clips::Retract(fact.raw) };
        match retract_error {
            clips::RetractError_RE_NO_ERROR => Ok(()),
            _ => Err(ClipsError::RetractFact),
        }
    }

    /// Registers a user-defined function (UDF) in the environment.
    ///
    /// # Arguments
    ///
    /// * `name` - Function name as callable from CLIPS
    /// * `return_types` - Expected return types for the function
    /// * `min_args` - Minimum number of arguments
    /// * `max_args` - Maximum number of arguments
    /// * `arg_types` - Expected argument types for each argument position
    /// * `function` - Rust closure implementing the function
    ///
    /// # Errors
    ///
    /// Returns [`ClipsError::InvalidString`] if `name` contains an interior NUL byte,
    /// or one of the `AddUDF*` variants if CLIPS rejects the registration.
    ///
    /// # Example
    ///
    /// ```
    /// # use clips::{Environment, Type, ClipsValue};
    /// # let mut env = Environment::new().unwrap();
    /// env.add_udf(
    ///     "double",
    ///     vec![Type::VOID | Type::INTEGER],
    ///     1,
    ///     1,
    ///     vec![vec![Type::INTEGER]],
    ///     |_env, ctx| {
    ///         if let Some(ClipsValue::Integer(n)) = ctx.get_next_argument(Type::INTEGER) {
    ///             ClipsValue::Integer(n * 2)
    ///         } else {
    ///             ClipsValue::Void()
    ///         }
    ///     },
    /// ).unwrap();
    /// ```
    pub fn add_udf<F>(&mut self, name: impl AsRef<str>, return_types: Vec<Type>, min_args: u16, max_args: u16, arg_types: Vec<Vec<Type>>, function: F) -> Result<(), ClipsError>
    where
        F: Fn(&mut UdfEnv<'_>, &mut UDFContext) -> ClipsValue + 'static,
    {
        udf::register_udf(&self.inner, name.as_ref(), return_types, min_args, max_args, arg_types, function)
    }

    /// Clears all constructs (facts, rules, templates) from the environment.
    ///
    /// # Errors
    ///
    /// Returns `ClipsError::ClearError` if the clear operation fails.
    pub fn clear(&mut self) -> Result<(), ClipsError> {
        if unsafe { clips::Clear(self.inner.raw) } { Ok(()) } else { Err(ClipsError::Clear) }
    }

    /// Loads CLIPS constructs from a string.
    ///
    /// # Arguments
    ///
    /// * `string` - A CLIPS language string containing deftemplate, defrule, or other constructs
    ///
    /// # Errors
    ///
    /// Returns `ClipsError::LoadFromStringError` if parsing fails.
    pub fn load_from_str(&mut self, string: impl AsRef<str>) -> Result<(), ClipsError> {
        let string = string.as_ref();
        if unsafe { clips::LoadFromString(self.inner.raw, string.as_ptr() as *const c_char, string.len()) } { Ok(()) } else { Err(ClipsError::LoadFromString(string.to_owned())) }
    }

    /// Loads CLIPS constructs from a file.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the CLIPS file
    ///
    /// # Errors
    ///
    /// Returns `ClipsError::InvalidPath` if the path is not valid UTF-8,
    /// `ClipsError::InvalidString` if it contains an interior NUL byte,
    /// `ClipsError::LoadOpenFile` if the file cannot be opened,
    /// or `ClipsError::LoadParsing` if parsing fails.
    pub fn load(&mut self, path: impl AsRef<Path>) -> Result<(), ClipsError> {
        let path_str = path.as_ref().to_str().ok_or(ClipsError::InvalidPath)?;
        let path_cstr = CString::new(path_str)?;
        let load_error = unsafe { clips::Load(self.inner.raw, path_cstr.as_ptr()) };

        match load_error {
            clips::LoadError_LE_NO_ERROR => Ok(()),
            clips::LoadError_LE_OPEN_FILE_ERROR => Err(ClipsError::LoadOpenFile(path_str.to_owned())),
            clips::LoadError_LE_PARSING_ERROR => Err(ClipsError::LoadParsing(path_str.to_owned())),
            _ => unreachable!(),
        }
    }

    /// Builds a single construct from a string.
    ///
    /// Similar to `load_from_str`, but for a single construct.
    ///
    /// # Arguments
    ///
    /// * `construct` - A CLIPS construct string (e.g., "(deftemplate foo (slot x))")
    ///
    /// # Errors
    ///
    /// Returns `ClipsError::InvalidString` if the string contains an interior NUL byte,
    /// or `ClipsError::BuildParsing` if the construct is invalid.
    pub fn build(&mut self, construct: impl AsRef<str>) -> Result<(), ClipsError> {
        let construct = construct.as_ref();
        let construct_cstr = CString::new(construct)?;
        let build_error = unsafe { clips::Build(self.inner.raw, construct_cstr.as_ptr()) };
        match build_error {
            clips::BuildError_BE_NO_ERROR => Ok(()),
            clips::BuildError_BE_COULD_NOT_BUILD_ERROR | clips::BuildError_BE_CONSTRUCT_NOT_FOUND_ERROR | clips::BuildError_BE_PARSING_ERROR => Err(ClipsError::BuildParsing(construct.to_owned())),
            _ => unreachable!(),
        }
    }

    /// Resets the environment to its initial state.
    ///
    /// This executes deffacts and initial-fact, preparing the engine for rule execution.
    pub fn reset(&mut self) {
        unsafe { clips::Reset(self.inner.raw) };
    }

    /// Runs the inference engine until no more rules fire or the limit is reached.
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum number of rule firings. Use -1 for no limit.
    ///
    /// # Returns
    ///
    /// The number of rules that fired.
    pub fn run(&mut self, limit: i64) -> i64 {
        unsafe { clips::Run(self.inner.raw, limit) }
    }
}

impl Env for Environment {
    fn fact_builder(&mut self, template_name: impl AsRef<str>) -> Result<FactBuilder<'_>, ClipsError> {
        Environment::fact_builder(self, template_name)
    }

    fn fact_modifier(&mut self, fact: &Fact) -> Result<FactModifier<'_>, ClipsError> {
        Environment::fact_modifier(self, fact)
    }

    fn multifield_builder(&mut self, size: usize) -> Result<MultifieldBuilder<'_>, ClipsError> {
        Environment::multifield_builder(self, size)
    }

    fn retract_fact(&mut self, fact: Fact) -> Result<(), ClipsError> {
        Environment::retract_fact(self, fact)
    }
}

/// Errors that can occur when using the CLIPS environment.
#[derive(Debug)]
pub enum ClipsError {
    /// Failed to create a new CLIPS environment.
    CreateEnvironment,
    /// Failed to clear the environment.
    Clear,
    /// Failed to load constructs from a string.
    LoadFromString(String),
    /// Failed to build a construct (contains the construct string).
    BuildParsing(String),
    /// Failed to open a file during load (contains the file path).
    LoadOpenFile(String),
    /// Failed to parse a file or string during load (contains the source).
    LoadParsing(String),
    /// Deftemplate not found when creating a fact builder (contains the template name).
    DeftemplateNotFound(String),
    /// Failed to create a fact modifier (e.g., the fact was already retracted).
    FactModifier,
    /// A slot was not found in a fact template (contains the slot name).
    PutSlotSlotNotFound(String),
    /// Type mismatch when setting a slot value (contains the slot name).
    PutSlotType(String),
    /// Invalid range for a slot value (contains the slot name).
    PutSlotRange(String),
    /// Invalid value for a slot (contains the slot name).
    PutSlotAllowedValues(String),
    /// Invalid number of values for a multislot (contains the slot name).
    PutSlotCardinality(String),
    /// Target fact is no longer valid (contains the slot name).
    PutSlotInvalidTarget(String),
    /// Failed to create a multifield builder.
    MultifieldBuilder(usize),
    /// Failed to assert a fact built with the fact builder.
    AssertFact,
    /// Failed to modify a fact using the fact modifier.
    ModifyFact,
    /// Failed to retract a fact.
    RetractFact,
    /// Minimum number of arguments exceeds maximum for a UDF (contains the function name).
    AddUDFMinExceedsMax(String),
    /// Function name is already in use (contains the function name).
    AddUDFFunctionNameInUse(String),
    /// Invalid argument type for a UDF (contains the function name).
    AddUDFInvalidArgumentType(String),
    /// Invalid return type for a UDF (contains the function name).
    AddUDFInvalidReturnType(String),
    /// Invalid string error (contains the underlying NulError).
    InvalidString(std::ffi::NulError),
    /// A file path was not valid UTF-8.
    InvalidPath,
    /// A fact or multifield belonged to a different environment.
    EnvironmentMismatch,
}

impl From<ffi::NulError> for ClipsError {
    fn from(err: ffi::NulError) -> Self {
        ClipsError::InvalidString(err)
    }
}

impl error::Error for ClipsError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            ClipsError::InvalidString(e) => Some(e),
            _ => None,
        }
    }
}

impl fmt::Display for ClipsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self {
            ClipsError::CreateEnvironment => write!(f, "Failed to create environment"),
            ClipsError::Clear => write!(f, "Failed to clear environment"),
            ClipsError::LoadFromString(s) => write!(f, "Failed to load from string: {s}"),
            ClipsError::BuildParsing(s) => write!(f, "Failed to build construct: {s}"),
            ClipsError::LoadOpenFile(s) => write!(f, "Failed to open file: {s}"),
            ClipsError::LoadParsing(s) => write!(f, "Failed to parse file: {s}"),
            ClipsError::DeftemplateNotFound(s) => write!(f, "Deftemplate '{s}' not found"),
            ClipsError::FactModifier => write!(f, "Failed to create fact modifier"),
            ClipsError::PutSlotSlotNotFound(s) => write!(f, "Slot '{s}' not found"),
            ClipsError::PutSlotType(s) => write!(f, "Type error for '{s}' slot"),
            ClipsError::PutSlotRange(s) => write!(f, "Range error for '{s}' slot"),
            ClipsError::PutSlotAllowedValues(s) => write!(f, "Allowed values error for '{s}' slot"),
            ClipsError::PutSlotCardinality(s) => write!(f, "Cardinality error for slot: {s}"),
            ClipsError::PutSlotInvalidTarget(s) => write!(f, "Invalid target fact for slot: {s}"),
            ClipsError::MultifieldBuilder(s) => write!(f, "Failed to create multifield builder of size {s}"),
            ClipsError::AssertFact => write!(f, "Failed to assert fact"),
            ClipsError::ModifyFact => write!(f, "Failed to modify fact"),
            ClipsError::RetractFact => write!(f, "Failed to retract fact"),
            ClipsError::AddUDFMinExceedsMax(s) => write!(f, "Minimum number of arguments exceeds maximum for '{s}' UDF"),
            ClipsError::AddUDFFunctionNameInUse(s) => write!(f, "Function name '{s}' is already in use"),
            ClipsError::AddUDFInvalidArgumentType(s) => write!(f, "Invalid argument type for '{s}' UDF"),
            ClipsError::AddUDFInvalidReturnType(s) => write!(f, "Invalid return type for '{s}' UDF"),
            ClipsError::InvalidString(e) => write!(f, "Invalid string: {}", e),
            ClipsError::InvalidPath => write!(f, "Path is not valid UTF-8"),
            ClipsError::EnvironmentMismatch => write!(f, "Object belongs to a different CLIPS environment"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering},
    };

    #[test]
    fn test_environment_creation() {
        let env = Environment::new();
        assert!(env.is_ok());
    }

    #[test]
    fn test_environment_clear() {
        let mut env = Environment::new().unwrap();
        let result = env.clear();
        assert!(result.is_ok());
    }

    #[test]
    fn test_load_from_string() {
        let mut env = Environment::new().unwrap();
        let result = env.load_from_str("(deftemplate test_deftemplate)");
        assert!(result.is_ok());
    }

    #[test]
    fn test_load_from_string_error() {
        let mut env = Environment::new().unwrap();
        let result = env.load_from_str("(deftemplate test_deftemplate");
        assert!(matches!(result, Err(ClipsError::LoadFromString(_))));
    }

    #[test]
    #[ignore]
    fn test_load_from_file() {
        let mut env = Environment::new().unwrap();
        let result = env.load("test.clp");
        assert!(result.is_ok());
    }

    #[test]
    fn test_load_from_file_error() {
        let mut env = Environment::new().unwrap();
        let result = env.load("non_existent_file.clp");
        assert!(matches!(result, Err(ClipsError::LoadOpenFile(_))));
    }

    #[test]
    fn test_run() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deffacts test_facts (initial-fact))").unwrap();
        let result = env.run(-1);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_fact_builder() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate test_template (slot test_slot))").unwrap();
        let fact = env.fact_builder("test_template").unwrap().put_symbol("test_slot", "test_value").unwrap().assert();
        assert!(fact.is_ok());
    }

    #[test]
    fn test_fact_modifier() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate test_template (slot a) (slot b))").unwrap();

        let fact = env.fact_builder("test_template").unwrap().put_int("a", 1).unwrap().put_symbol("b", "x").unwrap().assert().unwrap();

        let updated_fact = env.fact_modifier(&fact).unwrap().put_int("a", 42).unwrap().put_symbol("b", "y").unwrap().modify();
        assert!(updated_fact.is_ok());
    }

    #[test]
    fn test_fact_modifier_slot_not_found() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate test_template (slot a))").unwrap();

        let fact = env.fact_builder("test_template").unwrap().put_int("a", 1).unwrap().assert().unwrap();

        let result = env.fact_modifier(&fact).unwrap().put_int("missing", 2);
        assert!(matches!(result, Err(ClipsError::PutSlotSlotNotFound(_))));
    }

    #[test]
    fn test_fact_modifier_range_error() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate test_range_template (slot value (type FLOAT) (range 0.0 10.0)))").unwrap();

        let fact = env.fact_builder("test_range_template").unwrap().put_float("value", 5.0).unwrap().assert().unwrap();

        let result = env.fact_modifier(&fact).unwrap().put_float("value", 99.0);
        assert!(matches!(result, Err(ClipsError::PutSlotRange(_))));
    }

    #[test]
    fn test_fact_modifier_allowed_values_error() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate test_allowed_template (slot color (allowed-symbols red green blue)))").unwrap();

        let fact = env.fact_builder("test_allowed_template").unwrap().put_symbol("color", "red").unwrap().assert().unwrap();

        let result = env.fact_modifier(&fact).unwrap().put_symbol("color", "yellow");
        assert!(matches!(result, Err(ClipsError::PutSlotAllowedValues(_))));
    }

    #[test]
    fn test_retract_fact() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate item (slot id))").unwrap();

        let fact = env.fact_builder("item").unwrap().put_int("id", 1).unwrap().assert().unwrap();

        assert!(env.retract_fact(fact).is_ok());
    }

    #[test]
    fn test_fact_and_multifield_outlive_environment() {
        let (fact, mf) = {
            let mut env = Environment::new().unwrap();
            env.load_from_str("(deftemplate item (multislot values))").unwrap();

            let mf = env.multifield_builder(2).unwrap().put_int(10).put_symbol("abc").unwrap().create();

            let fact = env.fact_builder("item").unwrap().put_multifield("values", &mf).unwrap().assert().unwrap();

            (fact, mf)
        };

        // `env` has been dropped, but `Rc<EnvironmentInner>` keeps the environment valid until `fact` and `mf` are dropped.
        assert_eq!(mf.len(), 2);
        assert!(fact.to_string().contains("10 abc"));
    }

    #[test]
    fn test_environment_mismatch() {
        let mut env1 = Environment::new().unwrap();
        let mut env2 = Environment::new().unwrap();
        env1.load_from_str("(deftemplate item (multislot values))").unwrap();
        env2.load_from_str("(deftemplate item (multislot values))").unwrap();

        let mf1 = env1.multifield_builder(1).unwrap().put_int(1).create();
        let fact1 = env1.fact_builder("item").unwrap().put_multifield("values", &mf1).unwrap().assert().unwrap();

        assert!(matches!(env2.fact_builder("item").unwrap().put_multifield("values", &mf1), Err(ClipsError::EnvironmentMismatch)));
        assert!(matches!(env2.fact_modifier(&fact1), Err(ClipsError::EnvironmentMismatch)));
        assert!(matches!(env2.retract_fact(fact1), Err(ClipsError::EnvironmentMismatch)));
    }

    #[test]
    fn test_multifield_builder() {
        let mut env = Environment::new().unwrap();
        let multifield = env.multifield_builder(3).unwrap().put_int(42).put_float(2.15).put_symbol("test_symbol").unwrap().create();
        assert!(!multifield.is_empty());
        assert_eq!(multifield.len(), 3);
    }

    #[test]
    fn test_add_udf() {
        let mut env = Environment::new().unwrap();
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();

        env.add_udf("test_udf", vec![Type::VOID], 0, 0, vec![], move |_env, _ctx| {
            called_clone.store(true, Ordering::SeqCst);
            ClipsValue::Void()
        })
        .unwrap();

        env.load_from_str("(defrule test_rule => (test_udf))").unwrap();
        env.run(-1);

        assert!(called.load(Ordering::SeqCst));
    }

    #[test]
    fn test_add_udf_with_args() {
        let mut env = Environment::new().unwrap();
        let value = Arc::new(AtomicI64::new(0));
        let value_clone = value.clone();

        env.add_udf("test_udf_args", vec![Type::VOID], 1, 1, vec![vec![Type::INTEGER]], move |_env, ctx| {
            let arg = ctx.get_next_argument(Type::INTEGER).unwrap();
            if let ClipsValue::Integer(i) = arg {
                value_clone.store(i, Ordering::SeqCst);
            }
            ClipsValue::Void()
        })
        .unwrap();

        env.load_from_str("(defrule test_rule_args => (test_udf_args 42))").unwrap();
        env.run(-1);

        assert_eq!(value.load(Ordering::SeqCst), 42);
    }

    #[test]
    fn test_add_udf_with_multifield_argument() {
        let mut env = Environment::new().unwrap();
        let called = Arc::new(AtomicBool::new(false));
        let valid = Arc::new(AtomicBool::new(false));
        let called_clone = called.clone();
        let valid_clone = valid.clone();

        env.add_udf("test_udf_multifield", vec![Type::VOID], 1, 1, vec![vec![Type::MULTIFIELD]], move |_env, ctx| {
            called_clone.store(true, Ordering::SeqCst);
            let arg = ctx.get_next_argument(Type::MULTIFIELD).unwrap();
            let is_valid = match arg {
                ClipsValue::Multifield(vals) => vals.len() == 4 && matches!(vals[0], ClipsValue::Integer(1)) && matches!(vals[1], ClipsValue::Float(v) if (v - 2.5).abs() < f64::EPSILON) && matches!(vals[2], ClipsValue::Symbol(ref s) if s == "hello") && matches!(vals[3], ClipsValue::String(ref s) if s == "world"),
                _ => false,
            };
            valid_clone.store(is_valid, Ordering::SeqCst);
            ClipsValue::Void()
        })
        .unwrap();

        env.load_from_str("(defrule test_rule_multifield => (test_udf_multifield (create$ 1 2.5 hello \"world\")))").unwrap();
        env.run(-1);

        assert!(called.load(Ordering::SeqCst));
        assert!(valid.load(Ordering::SeqCst));
    }

    #[test]
    fn test_add_udf_with_empty_multifield_argument() {
        let mut env = Environment::new().unwrap();
        let called = Arc::new(AtomicBool::new(false));
        let len = Arc::new(AtomicUsize::new(usize::MAX));
        let called_clone = called.clone();
        let len_clone = len.clone();

        env.add_udf("test_udf_empty_multifield", vec![Type::VOID], 1, 1, vec![vec![Type::MULTIFIELD]], move |_env, ctx| {
            called_clone.store(true, Ordering::SeqCst);
            let arg = ctx.get_next_argument(Type::MULTIFIELD).unwrap();
            let length = match arg {
                ClipsValue::Multifield(vals) => vals.len(),
                _ => usize::MAX,
            };
            len_clone.store(length, Ordering::SeqCst);
            ClipsValue::Void()
        })
        .unwrap();

        env.load_from_str("(defrule test_rule_empty_multifield => (test_udf_empty_multifield (create$)))").unwrap();
        env.run(-1);

        assert!(called.load(Ordering::SeqCst));
        assert_eq!(len.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn test_udf_returning_multifield() {
        let mut env = Environment::new().unwrap();
        let seen = Arc::new(AtomicBool::new(false));
        let seen_clone = seen.clone();

        env.add_udf("make_mf", vec![Type::MULTIFIELD], 0, 0, vec![], |_env, _ctx| ClipsValue::Multifield(vec![ClipsValue::Integer(10), ClipsValue::Multifield(vec![ClipsValue::Symbol("ok".into())])])).unwrap();

        env.add_udf("check_mf", vec![Type::VOID], 1, 1, vec![vec![Type::MULTIFIELD]], move |_env, ctx| {
            if let Some(ClipsValue::Multifield(vals)) = ctx.get_next_argument(Type::MULTIFIELD) {
                let ok = vals.len() == 2 && matches!(vals[0], ClipsValue::Integer(10)) && matches!(vals[1], ClipsValue::Symbol(ref s) if s == "ok");
                seen_clone.store(ok, Ordering::SeqCst);
            }
            ClipsValue::Void()
        })
        .unwrap();

        env.load_from_str("(defrule r => (check_mf (make_mf)))").unwrap();
        env.run(-1);
        assert!(seen.load(Ordering::SeqCst));
    }

    #[test]
    fn test_udf_multifield_subslice_from_pattern() {
        let mut env = Environment::new().unwrap();
        let sum = Arc::new(AtomicI64::new(-1));
        let sum_clone = sum.clone();

        env.add_udf("sum_mf", vec![Type::VOID], 1, 1, vec![vec![Type::MULTIFIELD]], move |_env, ctx| {
            if let Some(ClipsValue::Multifield(vals)) = ctx.get_next_argument(Type::MULTIFIELD) {
                let total: i64 = vals
                    .into_iter()
                    .filter_map(|v| match v {
                        ClipsValue::Integer(n) => Some(n),
                        _ => None,
                    })
                    .sum();
                sum_clone.store(total, Ordering::SeqCst);
            }
            ClipsValue::Void()
        })
        .unwrap();

        env.load_from_str(
            "(deftemplate nums (multislot v))
             (deffacts init (nums (v 100 2 3 200)))
             (defrule r (nums (v ?first $?mid ?last)) => (sum_mf $?mid))",
        )
        .unwrap();
        env.reset();
        env.run(-1);
        assert_eq!(sum.load(Ordering::SeqCst), 5);
    }

    #[test]
    fn test_udf_panic_does_not_abort() {
        let mut env = Environment::new().unwrap();
        let after = Arc::new(AtomicBool::new(false));
        let after_clone = after.clone();

        env.add_udf("boom", vec![Type::VOID], 0, 0, vec![], |_env, _ctx| {
            panic!("simulated udf panic");
        })
        .unwrap();

        env.add_udf("mark", vec![Type::VOID], 0, 0, vec![], move |_env, _ctx| {
            after_clone.store(true, Ordering::SeqCst);
            ClipsValue::Void()
        })
        .unwrap();

        env.load_from_str("(defrule r => (boom) (mark))").unwrap();
        env.run(-1);
        assert!(!after.load(Ordering::SeqCst));
    }

    #[test]
    fn test_build() {
        let mut env = Environment::new().unwrap();
        let result = env.build("(deftemplate test_build_template (slot test_slot))");
        assert!(result.is_ok());
    }

    #[test]
    fn test_build_error() {
        let mut env = Environment::new().unwrap();
        let result = env.build("(deftemplate test_build_template");
        assert!(matches!(result, Err(ClipsError::BuildParsing(_))));
    }

    #[test]
    fn test_put_slot_range_error() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate test_range_template (slot value (type FLOAT) (range 0.0 10.0)))").unwrap();
        let result = env.fact_builder("test_range_template").unwrap().put_float("value", 99.0);
        assert!(matches!(result, Err(ClipsError::PutSlotRange(_))));
    }

    #[test]
    fn test_put_slot_allowed_values_error() {
        let mut env = Environment::new().unwrap();
        env.load_from_str("(deftemplate test_allowed_template (slot color (allowed-symbols red green blue)))").unwrap();
        let result = env.fact_builder("test_allowed_template").unwrap().put_symbol("color", "yellow");
        assert!(matches!(result, Err(ClipsError::PutSlotAllowedValues(_))));
    }

    #[test]
    fn test_invalid_string_with_interior_nul() {
        let mut env = Environment::new().unwrap();
        assert!(matches!(env.build("(deftemplate bad\0name)"), Err(ClipsError::InvalidString(_))));
    }

    #[test]
    fn variadic_udf_accepts_extra_arguments() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };

        let mut env = Environment::new().unwrap();
        let seen = Arc::new(AtomicUsize::new(0));
        let seen_cb = Arc::clone(&seen);

        env.add_udf("variadic", vec![Type::VOID], 2, u16::MAX, vec![vec![Type::SYMBOL]], move |_env, ctx| {
            let mut count = 0;
            while ctx.has_next_argument() {
                if ctx.get_next_argument(Type::SYMBOL | Type::INTEGER).is_some() {
                    count += 1;
                } else {
                    ctx.throw_error();
                    break;
                }
            }
            seen_cb.store(count, Ordering::SeqCst);
            ClipsValue::Void()
        })
        .unwrap();

        env.build("(defrule r => (variadic a 1 b 2))").unwrap();
        assert_eq!(env.run(-1), 1);
        assert_eq!(seen.load(Ordering::SeqCst), 4);
    }
}
