//! Frozen owner inputs are data sources, never agent write destinations.
use serde_json::Value;
fn paths(intake: &Value) -> Vec<&str> {
    let mut paths = Vec::new();
    intake["required_owned_rust_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|call| call["source_path"].as_str())
        .for_each(|path| paths.push(path));
    intake["required_rust_checks"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|check| check["tests_path"].as_str())
        .for_each(|path| paths.push(path));
    intake["python_check_contracts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|check| check["tests_path"].as_str())
        .for_each(|path| paths.push(path));
    intake["python_check_contracts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|check| check["frozen_inputs"].as_object())
        .flat_map(|inputs| inputs.keys().map(String::as_str))
        .for_each(|path| paths.push(path));
    intake["dotnet_check_contracts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|check| check["frozen_inputs"].as_object())
        .flat_map(|inputs| inputs.keys().map(String::as_str))
        .for_each(|path| paths.push(path));
    intake["ceo_source_files"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|file| file["path"].as_str())
        .for_each(|path| paths.push(path));
    intake["angular_check_contracts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|check| check["frozen_inputs"].as_object())
        .flat_map(|inputs| inputs.keys().map(String::as_str))
        .for_each(|path| paths.push(path));
    let registry = crate::Registry::new();
    intake["ceo_source_inputs"]
        .as_array()
        .into_iter()
        .flatten()
        .for_each(|input| {
            paths.extend(
                registry.file_inputs(input["tool"].as_str().unwrap_or(""), &input["arguments"]),
            )
        });
    paths
}
pub(crate) fn protected(intake: &Value, path: &str) -> bool {
    paths(intake).contains(&path)
}
pub(crate) fn write_protected(
    root: &std::path::Path,
    intake: &Value,
    path: &str,
) -> anyhow::Result<bool> {
    let inputs = paths(intake);
    if inputs.contains(&path) {
        return Ok(true);
    }
    if inputs.is_empty() {
        return Ok(false);
    }
    let directory = match crate::workspace::open(root, false) {
        Ok(directory) => directory,
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
        {
            return Ok(false)
        }
        Err(error) => return Err(error),
    };
    for input in inputs {
        if directory.same_file(path, input)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Shared frozen-input and new-file admission; publication still uses the
/// descriptor-relative no-replace workspace operation.
pub(crate) fn require_new_destination(
    context: &crate::ToolContext<'_>,
    path: &str,
    limit: usize,
) -> anyhow::Result<()> {
    let root = context.authority.workspace(context.scope)?;
    let intake: String = context.db.query_row(
        "SELECT intake FROM jobs WHERE run_id=?1",
        [context.scope.run.to_string()],
        |row| row.get(0),
    )?;
    anyhow::ensure!(
        !crate::owner_inputs::write_protected(
            &root,
            &serde_json::from_str::<Value>(&intake)?,
            path
        )?,
        "frozen owner inputs cannot be artifact destinations"
    );
    let directory = crate::workspace::open(&root, true)?;
    match directory.read_bytes_complete(path, limit) {
        Ok(_) => anyhow::bail!("artifact output exists; inspect its hash before retrying"),
        Err(error)
            if error
                .downcast_ref::<std::io::Error>()
                .is_some_and(|error| error.kind() == std::io::ErrorKind::NotFound) =>
        {
            Ok(())
        }
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn angular_owner_controls_are_protected_through_hardlink_aliases() {
        let root =
            std::env::temp_dir().join(format!("gents-angular-owner-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let root = root.canonicalize().unwrap();
        std::fs::write(root.join("angular.json"), "{}").unwrap();
        std::fs::write(root.join("main.ts"), "source").unwrap();
        let intake = serde_json::json!({"angular_check_contracts":[{"frozen_inputs":{"angular.json":"frozen"}}]});
        assert!(super::write_protected(&root, &intake, "angular.json").unwrap());
        assert!(!super::write_protected(&root, &intake, "main.ts").unwrap());
        std::fs::hard_link(root.join("angular.json"), root.join("alias.json")).unwrap();
        assert!(super::write_protected(&root, &intake, "angular.json").unwrap());
        assert!(super::write_protected(&root, &intake, "alias.json").is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
