//! JSON Schema generation and validation

use crate::error::{Error, Result};
use schemars::{schema::RootSchema, JsonSchema};
use serde_json::Value;

/// Schema registry for managing multiple schemas
#[derive(Debug, Default)]
pub struct SchemaRegistry {
    schemas: std::collections::HashMap<String, RootSchema>,
}

impl SchemaRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a schema for a type
    pub fn register<T: JsonSchema>(&mut self, name: &str) {
        let schema = schemars::schema_for!(T);
        self.schemas.insert(name.to_string(), schema);
    }

    /// Get a schema by name
    pub fn get(&self, name: &str) -> Option<&RootSchema> {
        self.schemas.get(name)
    }

    /// Get all registered schema names
    pub fn names(&self) -> Vec<String> {
        self.schemas.keys().cloned().collect()
    }

    /// Write all schemas to a directory
    pub fn write_all(&self, dir: impl AsRef<std::path::Path>) -> Result<()> {
        let dir = dir.as_ref();
        std::fs::create_dir_all(dir)?;

        for (name, schema) in &self.schemas {
            let path = dir.join(format!("{}.json", name));
            let json = serde_json::to_string_pretty(schema)?;
            std::fs::write(path, json)?;
        }
        Ok(())
    }
}

/// Validate a JSON value against a schema
pub fn validate_json(schema: &RootSchema, value: &Value) -> Result<Vec<String>> {
    let mut errors = Vec::new();
    let schema = serde_json::to_value(schema)?;
    let validator =
        jsonschema::validator_for(&schema).map_err(|e| Error::Validation(e.to_string()))?;

    for error in validator.iter_errors(value) {
        errors.push(format!("{}: {}", error.instance_path, error));
    }

    Ok(errors)
}

/// Generate schema for a type and return as JSON string
pub fn generate_schema_json<T: JsonSchema>() -> Result<String> {
    let schema = schemars::schema_for!(T);
    let json = serde_json::to_string_pretty(&schema)?;
    Ok(json)
}

/// Generate schema for BrainConfig
pub fn brain_config_schema() -> RootSchema {
    schemars::schema_for!(crate::config::BrainConfig)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::BrainConfig;

    #[test]
    fn test_schema_generation() {
        let schema = brain_config_schema();
        let title = schema
            .schema
            .metadata
            .as_ref()
            .and_then(|m| m.title.as_deref());
        assert_eq!(title, Some("BrainConfig"));
    }

    #[test]
    fn default_config_validates_and_bad_type_does_not() {
        let schema = brain_config_schema();
        let good = serde_json::to_value(BrainConfig::default()).unwrap();
        assert!(validate_json(&schema, &good).unwrap().is_empty());

        let mut bad = good;
        bad["inference"]["max_parallel"] = serde_json::json!("two");
        let errors = validate_json(&schema, &bad).unwrap();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("/inference/max_parallel"));
    }

    #[test]
    fn test_schema_registry() {
        let mut registry = SchemaRegistry::new();
        registry.register::<BrainConfig>("brain-config");
        assert!(registry.get("brain-config").is_some());
    }
}
