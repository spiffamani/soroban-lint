use crate::runner::LintResult;
use std::collections::HashSet;

/// Detects DataKey enum variants that are defined but never used in storage operations
pub fn check(source: &str, file: &str) -> Vec<LintResult> {
    let mut results = Vec::new();

    // Phase 1: Collect all DataKey variant names from enum definitions
    let mut variants: Vec<(String, usize)> = Vec::new(); // (name, line)
    let mut in_data_key_enum = false;

    for (i, line) in source.lines().enumerate() {
        let line_num = i + 1;
        let trimmed = line.trim();

        // Detect the start of a DataKey enum (could be named DataKey, StorageKey, etc.)
        if trimmed.starts_with("enum ")
            && (trimmed.contains("DataKey")
                || trimmed.contains("StorageKey")
                || trimmed.contains("Key"))
        {
            in_data_key_enum = true;
            continue;
        }

        if in_data_key_enum {
            // End of enum block
            if trimmed == "}" {
                in_data_key_enum = false;
                continue;
            }

            // Parse variant name (handle trailing commas, comments, etc.)
            let variant = trimmed
                .split("//")
                .next()
                .unwrap_or("")
                .trim()
                .trim_end_matches(',')
                .trim();

            if !variant.is_empty() && !variant.starts_with('{') && !variant.starts_with('(') {
                variants.push((variant.to_string(), line_num));
            }
        }
    }

    // If no DataKey variants found, skip
    if variants.is_empty() {
        return results;
    }

    // Phase 2: Collect which variants are actually used in storage operations
    let mut used_variants: HashSet<String> = HashSet::new();

    for line in source.lines() {
        let trimmed = line.trim();

        // Skip comments
        if trimmed.starts_with("//") {
            continue;
        }

        // Look for DataKey::Variant references
        for (variant_name, _) in &variants {
            let patterns = [
                format!("DataKey::{}", variant_name),
                format!("Key::{}", variant_name),
                format!("StorageKey::{}", variant_name),
            ];

            for pattern in &patterns {
                if trimmed.contains(pattern) {
                    used_variants.insert(variant_name.clone());
                }
            }
        }
    }

    // Phase 3: Report unused variants
    for (variant_name, line_num) in &variants {
        if !used_variants.contains(variant_name) {
            results.push(LintResult {
                rule: "unused_storage_key".to_string(),
                severity: "warning".to_string(),
                file: file.to_string(),
                line: *line_num,
                message: format!(
                    "Storage key variant `DataKey::{}` is defined but never used.",
                    variant_name
                ),
                help: format!(
                    "This variant appears to be unused. Either use it in a .get(), .set(), or .remove() call, or remove it to keep the contract clean."
                ),
            });
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_unused_variant() {
        let source = r#"
enum DataKey {
    Admin,
    UnusedKey,
}

fn init(env: &Env) {
    env.storage().instance().set(&DataKey::Admin, &true);
}
"#;
        let results = check(source, "test.rs");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].message, "Storage key variant `DataKey::UnusedKey` is defined but never used.");
    }

    #[test]
    fn no_warning_when_all_used() {
        let source = r#"
enum DataKey {
    Admin,
    Config,
}

fn init(env: &Env) {
    env.storage().instance().set(&DataKey::Admin, &true);
    env.storage().instance().get(&DataKey::Config);
}
"#;
        let results = check(source, "test.rs");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn skips_if_no_datakey_enum() {
        let source = r#"
enum Color {
    Red,
    Blue,
}
"#;
        let results = check(source, "test.rs");
        assert_eq!(results.len(), 0);
    }

    #[test]
    fn detects_multiple_unused() {
        let source = r#"
enum DataKey {
    Admin,
    Unused1,
    Unused2,
}

fn init(env: &Env) {
    env.storage().instance().set(&DataKey::Admin, &true);
}
"#;
        let results = check(source, "test.rs");
        assert_eq!(results.len(), 2);
    }
}
