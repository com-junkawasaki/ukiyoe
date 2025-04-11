//! Form Validation Utilities
//!
//! This module provides validation utilities for form components.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Validation rule type
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ValidationRule {
    /// Required field
    Required,
    /// Minimum length
    MinLength(usize),
    /// Maximum length
    MaxLength(usize),
    /// Regular expression pattern
    Pattern(String),
    /// Email format validation
    Email,
    /// Numeric value validation
    Numeric,
    /// Min value for numeric input
    MinValue(f64),
    /// Max value for numeric input
    MaxValue(f64),
    /// Custom validation with error message
    Custom(String),
}

/// Validation result
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValidationResult {
    /// Whether the validation passed
    pub valid: bool,
    /// Error message if validation failed
    pub message: Option<String>,
    /// Field name that failed validation
    pub field: Option<String>,
}

impl ValidationResult {
    /// Create a new validation result
    pub fn new(valid: bool, message: Option<String>, field: Option<String>) -> Self {
        Self { valid, message, field }
    }

    /// Create a valid result
    pub fn valid() -> Self {
        Self { valid: true, message: None, field: None }
    }

    /// Create an invalid result
    pub fn invalid(message: impl Into<String>, field: Option<impl Into<String>>) -> Self {
        Self {
            valid: false,
            message: Some(message.into()),
            field: field.map(|f| f.into()),
        }
    }
}

/// Form validator
#[derive(Debug, Clone, Default)]
pub struct FormValidator {
    /// Validation rules for each field
    rules: HashMap<String, Vec<ValidationRule>>,
    /// Custom validation functions
    custom_validators: HashMap<String, Box<dyn Fn(&str) -> ValidationResult + Send + Sync>>,
}

impl FormValidator {
    /// Create a new form validator
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a validation rule for a field
    pub fn add_rule(&mut self, field: impl Into<String>, rule: ValidationRule) {
        let field = field.into();
        self.rules.entry(field).or_insert_with(Vec::new).push(rule);
    }

    /// Add a validation rule for a field (builder pattern)
    pub fn with_rule(mut self, field: impl Into<String>, rule: ValidationRule) -> Self {
        self.add_rule(field, rule);
        self
    }

    /// Add required validation for a field
    pub fn required(self, field: impl Into<String>) -> Self {
        self.with_rule(field, ValidationRule::Required)
    }

    /// Add min length validation for a field
    pub fn min_length(self, field: impl Into<String>, length: usize) -> Self {
        self.with_rule(field, ValidationRule::MinLength(length))
    }

    /// Add max length validation for a field
    pub fn max_length(self, field: impl Into<String>, length: usize) -> Self {
        self.with_rule(field, ValidationRule::MaxLength(length))
    }

    /// Add pattern validation for a field
    pub fn pattern(self, field: impl Into<String>, pattern: impl Into<String>) -> Self {
        self.with_rule(field, ValidationRule::Pattern(pattern.into()))
    }

    /// Add email validation for a field
    pub fn email(self, field: impl Into<String>) -> Self {
        self.with_rule(field, ValidationRule::Email)
    }

    /// Add numeric validation for a field
    pub fn numeric(self, field: impl Into<String>) -> Self {
        self.with_rule(field, ValidationRule::Numeric)
    }

    /// Add min value validation for a field
    pub fn min_value(self, field: impl Into<String>, value: f64) -> Self {
        self.with_rule(field, ValidationRule::MinValue(value))
    }

    /// Add max value validation for a field
    pub fn max_value(self, field: impl Into<String>, value: f64) -> Self {
        self.with_rule(field, ValidationRule::MaxValue(value))
    }

    /// Validate a single field
    pub fn validate_field(&self, field: &str, value: &str) -> ValidationResult {
        // Get rules for the field
        if let Some(rules) = self.rules.get(field) {
            // Check each rule
            for rule in rules {
                let result = match rule {
                    ValidationRule::Required => {
                        if value.trim().is_empty() {
                            ValidationResult::invalid("This field is required", Some(field))
                        } else {
                            ValidationResult::valid()
                        }
                    },
                    ValidationRule::MinLength(min) => {
                        if value.len() < *min {
                            ValidationResult::invalid(
                                format!("Minimum length is {} characters", min),
                                Some(field)
                            )
                        } else {
                            ValidationResult::valid()
                        }
                    },
                    ValidationRule::MaxLength(max) => {
                        if value.len() > *max {
                            ValidationResult::invalid(
                                format!("Maximum length is {} characters", max),
                                Some(field)
                            )
                        } else {
                            ValidationResult::valid()
                        }
                    },
                    ValidationRule::Pattern(pattern) => {
                        // Simple pattern matching, in a real implementation this would use regex
                        if !value.contains(pattern) {
                            ValidationResult::invalid(
                                "Value does not match the required pattern",
                                Some(field)
                            )
                        } else {
                            ValidationResult::valid()
                        }
                    },
                    ValidationRule::Email => {
                        // Simple email validation
                        if !value.contains('@') || !value.contains('.') {
                            ValidationResult::invalid("Invalid email format", Some(field))
                        } else {
                            ValidationResult::valid()
                        }
                    },
                    ValidationRule::Numeric => {
                        if value.parse::<f64>().is_err() {
                            ValidationResult::invalid("Value must be a number", Some(field))
                        } else {
                            ValidationResult::valid()
                        }
                    },
                    ValidationRule::MinValue(min) => {
                        match value.parse::<f64>() {
                            Ok(num) if num < *min => {
                                ValidationResult::invalid(
                                    format!("Value must be at least {}", min),
                                    Some(field)
                                )
                            },
                            Ok(_) => ValidationResult::valid(),
                            Err(_) => ValidationResult::invalid("Value must be a number", Some(field)),
                        }
                    },
                    ValidationRule::MaxValue(max) => {
                        match value.parse::<f64>() {
                            Ok(num) if num > *max => {
                                ValidationResult::invalid(
                                    format!("Value must be at most {}", max),
                                    Some(field)
                                )
                            },
                            Ok(_) => ValidationResult::valid(),
                            Err(_) => ValidationResult::invalid("Value must be a number", Some(field)),
                        }
                    },
                    ValidationRule::Custom(message) => {
                        // Check if we have a custom validator for this field
                        if let Some(validator) = self.custom_validators.get(field) {
                            validator(value)
                        } else {
                            // If no custom validator is found, use the provided message
                            ValidationResult::invalid(message, Some(field))
                        }
                    },
                };

                // Return early if validation failed
                if !result.valid {
                    return result;
                }
            }
        }

        // All rules passed
        ValidationResult::valid()
    }

    /// Validate multiple fields
    pub fn validate(&self, values: &HashMap<String, String>) -> Vec<ValidationResult> {
        let mut results = Vec::new();

        // Validate each field that has rules
        for (field, _) in &self.rules {
            if let Some(value) = values.get(field) {
                let result = self.validate_field(field, value);
                if !result.valid {
                    results.push(result);
                }
            } else {
                // Field is missing, check if it's required
                if self.rules.get(field).map_or(false, |rules| {
                    rules.iter().any(|rule| matches!(rule, ValidationRule::Required))
                }) {
                    results.push(ValidationResult::invalid(
                        "This field is required",
                        Some(field)
                    ));
                }
            }
        }

        results
    }

    /// Add a custom validator
    pub fn add_custom_validator<F>(&mut self, field: impl Into<String>, validator: F)
    where
        F: Fn(&str) -> ValidationResult + Send + Sync + 'static,
    {
        self.custom_validators.insert(field.into(), Box::new(validator));
    }
}

/// A form field with validation state
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FormField {
    /// Field name
    pub name: String,
    /// Field value
    pub value: String,
    /// Whether the field has been touched (user interaction)
    pub touched: bool,
    /// Whether the field has been modified
    pub dirty: bool,
    /// Validation errors
    pub errors: Vec<String>,
    /// Whether the field is valid
    pub valid: bool,
}

impl FormField {
    /// Create a new form field
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            touched: false,
            dirty: false,
            errors: Vec::new(),
            valid: true,
        }
    }

    /// Mark the field as touched
    pub fn touch(&mut self) {
        self.touched = true;
    }

    /// Update the field value
    pub fn update(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.dirty = true;
    }

    /// Set validation errors
    pub fn set_errors(&mut self, errors: Vec<String>) {
        self.errors = errors;
        self.valid = errors.is_empty();
    }

    /// Clear validation errors
    pub fn clear_errors(&mut self) {
        self.errors.clear();
        self.valid = true;
    }
}

/// Form state manager
#[derive(Debug, Clone, Default)]
pub struct FormState {
    /// Form fields
    fields: HashMap<String, FormField>,
    /// Form validator
    validator: FormValidator,
    /// Whether the form has been submitted
    submitted: bool,
    /// Whether the form is valid
    valid: bool,
}

impl FormState {
    /// Create a new form state
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a field to the form
    pub fn add_field(&mut self, name: impl Into<String>, value: impl Into<String>) {
        let name = name.into();
        let field = FormField::new(&name, value);
        self.fields.insert(name, field);
    }

    /// Add a field to the form (builder pattern)
    pub fn with_field(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.add_field(name, value);
        self
    }

    /// Set the form validator
    pub fn with_validator(mut self, validator: FormValidator) -> Self {
        self.validator = validator;
        self
    }

    /// Update a field value
    pub fn update_field(&mut self, name: &str, value: impl Into<String>) {
        if let Some(field) = self.fields.get_mut(name) {
            field.update(value);
            self.validate_field(name);
        }
    }

    /// Mark a field as touched
    pub fn touch_field(&mut self, name: &str) {
        if let Some(field) = self.fields.get_mut(name) {
            field.touch();
            self.validate_field(name);
        }
    }

    /// Validate a single field
    pub fn validate_field(&mut self, name: &str) {
        if let Some(field) = self.fields.get_mut(name) {
            let result = self.validator.validate_field(name, &field.value);
            if !result.valid {
                field.set_errors(vec![result.message.unwrap_or_else(|| "Invalid value".to_string())]);
            } else {
                field.clear_errors();
            }
        }
    }

    /// Validate all fields
    pub fn validate(&mut self) -> bool {
        // Prepare values map
        let values: HashMap<String, String> = self.fields
            .iter()
            .map(|(name, field)| (name.clone(), field.value.clone()))
            .collect();

        // Validate
        let results = self.validator.validate(&values);

        // Update field errors
        for result in &results {
            if let Some(field_name) = &result.field {
                if let Some(field) = self.fields.get_mut(field_name) {
                    if let Some(message) = &result.message {
                        field.set_errors(vec![message.clone()]);
                    }
                }
            }
        }

        // Update form validity
        self.valid = results.is_empty();
        self.valid
    }

    /// Submit the form
    pub fn submit(&mut self) -> bool {
        self.submitted = true;
        self.validate()
    }

    /// Get a reference to a field
    pub fn get_field(&self, name: &str) -> Option<&FormField> {
        self.fields.get(name)
    }

    /// Get a mutable reference to a field
    pub fn get_field_mut(&mut self, name: &str) -> Option<&mut FormField> {
        self.fields.get_mut(name)
    }

    /// Get all form field values
    pub fn get_values(&self) -> HashMap<String, String> {
        self.fields
            .iter()
            .map(|(name, field)| (name.clone(), field.value.clone()))
            .collect()
    }

    /// Check if the form is valid
    pub fn is_valid(&self) -> bool {
        self.valid
    }

    /// Check if the form has been submitted
    pub fn is_submitted(&self) -> bool {
        self.submitted
    }

    /// Reset the form to initial state
    pub fn reset(&mut self) {
        for field in self.fields.values_mut() {
            field.value = String::new();
            field.touched = false;
            field.dirty = false;
            field.errors.clear();
            field.valid = true;
        }
        self.submitted = false;
        self.valid = true;
    }
} 