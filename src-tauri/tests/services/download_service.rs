use passbolt::services::download_service::sanitize_filename;

#[test]
fn test_sanitize_normal_filename() {
    assert_eq!(sanitize_filename("passbolt-export.csv"), "passbolt-export.csv");
}

#[test]
fn test_sanitize_path_traversal_unix() {
    assert_eq!(sanitize_filename("../../../etc/passwd"), "passwd");
}

#[test]
fn test_sanitize_path_traversal_relative() {
    assert_eq!(sanitize_filename("../../secret.txt"), "secret.txt");
}

#[test]
fn test_sanitize_dotdot_only() {
    assert_eq!(sanitize_filename(".."), "download");
}

#[test]
fn test_sanitize_empty_string() {
    assert_eq!(sanitize_filename(""), "download");
}

#[test]
fn test_sanitize_absolute_path() {
    assert_eq!(sanitize_filename("/etc/passwd"), "passwd");
}

#[test]
fn test_sanitize_preserves_extension() {
    assert_eq!(sanitize_filename("../report.pdf"), "report.pdf");
}
