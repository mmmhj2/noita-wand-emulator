//! Common utils for handling Lua <-> Rust data interop.

use mlua::Value;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LuaDecodeError {
    #[error("expected {expected} arguments, got {actual}")]
    WrongArgumentCount {
        expected: usize,
        actual: usize,
    },
    #[error("argument {index} (`{field}`): expected {expected}, got {actual}")]
    InvalidField {
        index: usize,
        field: &'static str,
        expected: &'static str,
        actual: &'static str,
        detail: Option<&'static str>,
    },
}

pub(crate) struct LuaArguments<'a> {
    pub values: &'a [Value],
}

impl LuaArguments<'_> {
    pub fn string(
        &self,
        index: usize,
        field: &'static str,
        default: &str,
    ) -> Result<String, LuaDecodeError> {
        match &self.values[index] {
            Value::Nil => Ok(default.to_owned()),
            Value::String(value) => match value.to_str() {
                Ok(value) => Ok(value.to_string()),
                Err(_) => self.invalid(
                    index,
                    field,
                    "a UTF-8 string",
                    Some("the string contains invalid UTF-8"),
                ),
            },
            _ => self.invalid(index, field, "a UTF-8 string", None),
        }
    }

    pub fn boolean(
        &self,
        index: usize,
        field: &'static str,
        default: &bool,
    ) -> Result<bool, LuaDecodeError> {
        match &self.values[index] {
            Value::Nil => Ok(*default),
            Value::Boolean(value) => Ok(*value),
            _ => self.invalid(index, field, "a boolean", None),
        }
    }

    pub fn integer(
        &self,
        index: usize,
        field: &'static str,
        default: &i64,
    ) -> Result<i64, LuaDecodeError> {
        const I64_MIN_AS_F64: f64 = -9_223_372_036_854_775_808.0;
        const I64_MAX_EXCLUSIVE_AS_F64: f64 = 9_223_372_036_854_775_808.0;

        match &self.values[index] {
            Value::Nil => Ok(*default),
            Value::Integer(value) => Ok(*value),
            Value::Number(value) => {
                if !value.is_finite() {
                    return self.invalid(
                        index,
                        field,
                        "a finite i64-compatible number",
                        Some("number is not finite"),
                    );
                }

                // Lua has one numeric type (and Lua 5.1 always stores it as a
                // double). C++ integer fields narrow that number, so mirror
                // the truncation toward zero rather than rejecting fractional
                // values produced by action arithmetic.
                let truncated = value.trunc();
                if !(I64_MIN_AS_F64..I64_MAX_EXCLUSIVE_AS_F64).contains(&truncated) {
                    return self.invalid(
                        index,
                        field,
                        "a finite i64-compatible number",
                        Some("number is outside the i64 range"),
                    );
                }
                Ok(truncated as i64)
            }
            _ => self.invalid(index, field, "a finite i64-compatible number", None),
        }
    }

    pub fn float(
        &self,
        index: usize,
        field: &'static str,
        default: &f64,
    ) -> Result<f64, LuaDecodeError> {
        match &self.values[index] {
            Value::Nil => Ok(*default),
            Value::Integer(value) => Ok(*value as f64),
            Value::Number(value) if value.is_finite() => Ok(*value),
            Value::Number(_) => self.invalid(
                index,
                field,
                "a finite number",
                Some("number is not finite"),
            ),
            _ => self.invalid(index, field, "a finite number", None),
        }
    }

    pub fn invalid<T>(
        &self,
        index: usize,
        field: &'static str,
        expected: &'static str,
        detail: Option<&'static str>,
    ) -> Result<T, LuaDecodeError> {
        Err(LuaDecodeError::InvalidField {
            index,
            field,
            expected,
            actual: self.values[index].type_name(),
            detail,
        })
    }
}

pub trait NilToString {
    /// Unwraps a Lua nil-able type to its string representation, replacing
    /// `nil` value by `<nil>` string.
    fn unwrap_to_string(self) -> String;
}

impl<T> NilToString for Option<T> where T: ToString + mlua::FromLua {
    fn unwrap_to_string(self) -> String {
        match self {
            Some(t) => t.to_string(),
            None => "<nil>".to_string(),
        }
    }
}
