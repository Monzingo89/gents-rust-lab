//! Host-owned broker source closure; declaration alone grants no runtime access.
macro_rules! sources {
    ($($path:literal),* $(,)?) => {
        pub const SOURCES: &[(&str, &str)] = &[
            $(($path, include_str!(concat!("../", $path)))),*
        ];
    };
}

sources!(
    "scripts/company_tools.py",
    "scripts/_bootstrap.py",
    "config/public-network-policy.json",
    "helpers/__init__.py",
    "helpers/integrity.py",
    "helpers/public_research.py",
    "repository/__init__.py",
    "repository/model_inventory.py",
    "repository/local_sqlite.py",
    "service/__init__.py",
    "service/company_tools.py",
    "service/public_network.py",
    "service/company_client.py",
    "service/company_schedule.py",
    "extensions/__init__.py",
    "extensions/vision_tools.py",
    "extensions/document_renderer.py",
    "extensions/pdf_tools.py",
    "extensions/role_training.py",
    "extensions/weight_training_profiles.py",
    "extensions/weight_prompt_formats.py",
    "extensions/weight_task_evaluation.py",
);
