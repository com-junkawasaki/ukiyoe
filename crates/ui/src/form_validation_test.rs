#[cfg(test)]
mod form_validation_tests {
    use super::*;
    use crate::form_validation::{FormField, FormState, FormValidator, ValidationResult, ValidationRule};
    use std::collections::HashMap;

    #[test]
    fn test_validation_rule_required() {
        let validator = FormValidator::new().required("name");
        
        // Test with empty value
        let result = validator.validate_field("name", "");
        assert!(!result.valid);
        assert_eq!(result.message, Some("This field is required".to_string()));
        
        // Test with non-empty value
        let result = validator.validate_field("name", "John");
        assert!(result.valid);
    }

    #[test]
    fn test_validation_rule_min_length() {
        let validator = FormValidator::new().min_length("password", 6);
        
        // Test with too short value
        let result = validator.validate_field("password", "12345");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Minimum length is 6 characters".to_string()));
        
        // Test with long enough value
        let result = validator.validate_field("password", "123456");
        assert!(result.valid);
    }

    #[test]
    fn test_validation_rule_max_length() {
        let validator = FormValidator::new().max_length("username", 10);
        
        // Test with too long value
        let result = validator.validate_field("username", "verylongusername");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Maximum length is 10 characters".to_string()));
        
        // Test with short enough value
        let result = validator.validate_field("username", "user");
        assert!(result.valid);
    }

    #[test]
    fn test_validation_rule_email() {
        let validator = FormValidator::new().email("email");
        
        // Test with invalid email
        let result = validator.validate_field("email", "invalid");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Invalid email format".to_string()));
        
        // Test with valid email
        let result = validator.validate_field("email", "user@example.com");
        assert!(result.valid);
    }

    #[test]
    fn test_validation_rule_numeric() {
        let validator = FormValidator::new().numeric("age");
        
        // Test with non-numeric value
        let result = validator.validate_field("age", "twenty");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Value must be a number".to_string()));
        
        // Test with numeric value
        let result = validator.validate_field("age", "25");
        assert!(result.valid);
    }

    #[test]
    fn test_validation_rule_min_value() {
        let validator = FormValidator::new().min_value("age", 18.0);
        
        // Test with too small value
        let result = validator.validate_field("age", "17");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Value must be at least 18".to_string()));
        
        // Test with large enough value
        let result = validator.validate_field("age", "21");
        assert!(result.valid);
    }

    #[test]
    fn test_validation_rule_max_value() {
        let validator = FormValidator::new().max_value("age", 100.0);
        
        // Test with too large value
        let result = validator.validate_field("age", "101");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Value must be at most 100".to_string()));
        
        // Test with small enough value
        let result = validator.validate_field("age", "80");
        assert!(result.valid);
    }

    #[test]
    fn test_multiple_validation_rules() {
        let validator = FormValidator::new()
            .required("username")
            .min_length("username", 3)
            .max_length("username", 20);
        
        // Test with empty value (should fail required)
        let result = validator.validate_field("username", "");
        assert!(!result.valid);
        assert_eq!(result.message, Some("This field is required".to_string()));
        
        // Test with too short value
        let result = validator.validate_field("username", "ab");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Minimum length is 3 characters".to_string()));
        
        // Test with too long value
        let result = validator.validate_field("username", "abcdefghijklmnopqrstuvwxyz");
        assert!(!result.valid);
        assert_eq!(result.message, Some("Maximum length is 20 characters".to_string()));
        
        // Test with valid value
        let result = validator.validate_field("username", "john_doe");
        assert!(result.valid);
    }

    #[test]
    fn test_validate_multiple_fields() {
        let validator = FormValidator::new()
            .required("username")
            .email("email")
            .min_value("age", 18.0);
        
        let mut values = HashMap::new();
        values.insert("username".to_string(), "".to_string());
        values.insert("email".to_string(), "invalid".to_string());
        values.insert("age".to_string(), "16".to_string());
        
        let results = validator.validate(&values);
        
        // Should have 3 validation errors
        assert_eq!(results.len(), 3);
        
        // Fix username
        values.insert("username".to_string(), "john".to_string());
        let results = validator.validate(&values);
        
        // Should have 2 validation errors
        assert_eq!(results.len(), 2);
        
        // Fix email
        values.insert("email".to_string(), "john@example.com".to_string());
        let results = validator.validate(&values);
        
        // Should have 1 validation error
        assert_eq!(results.len(), 1);
        
        // Fix age
        values.insert("age".to_string(), "21".to_string());
        let results = validator.validate(&values);
        
        // Should have no validation errors
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn test_form_field() {
        let mut field = FormField::new("username", "john");
        
        assert_eq!(field.name, "username");
        assert_eq!(field.value, "john");
        assert!(!field.touched);
        assert!(!field.dirty);
        assert!(field.valid);
        assert_eq!(field.errors.len(), 0);
        
        // Touch the field
        field.touch();
        assert!(field.touched);
        
        // Update the field
        field.update("john_doe");
        assert_eq!(field.value, "john_doe");
        assert!(field.dirty);
        
        // Set errors
        field.set_errors(vec!["Error 1".to_string(), "Error 2".to_string()]);
        assert!(!field.valid);
        assert_eq!(field.errors.len(), 2);
        
        // Clear errors
        field.clear_errors();
        assert!(field.valid);
        assert_eq!(field.errors.len(), 0);
    }

    #[test]
    fn test_form_state() {
        // Create a validator
        let validator = FormValidator::new()
            .required("username")
            .email("email")
            .min_value("age", 18.0);
        
        // Create a form state
        let mut form = FormState::new()
            .with_field("username", "")
            .with_field("email", "invalid")
            .with_field("age", "16")
            .with_validator(validator);
        
        // Test initial state
        assert!(!form.is_submitted());
        
        // Validate the form (should fail)
        assert!(!form.validate());
        assert!(!form.is_valid());
        
        // Check field errors
        let username = form.get_field("username").unwrap();
        assert!(!username.valid);
        assert_eq!(username.errors.len(), 1);
        
        // Update fields to valid values
        form.update_field("username", "john");
        form.update_field("email", "john@example.com");
        form.update_field("age", "21");
        
        // Validate the form (should pass)
        assert!(form.validate());
        assert!(form.is_valid());
        
        // Test submission
        assert!(form.submit());
        assert!(form.is_submitted());
        
        // Reset the form
        form.reset();
        assert!(!form.is_submitted());
        
        // Fields should be empty
        let username = form.get_field("username").unwrap();
        assert_eq!(username.value, "");
        assert!(!username.touched);
        assert!(!username.dirty);
    }
} 