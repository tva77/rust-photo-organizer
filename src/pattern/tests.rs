#![forbid(unsafe_code)]

#[cfg(test)]
mod tests {
    use crate::metadata::FileMetadata;
    use crate::pattern::{Pattern, TokenResolver};
    use std::path::{Path, PathBuf};

    #[test]
    fn test_original_name_without_ext_token_appends_extension() {
        let pattern = Pattern::parse("{original_name}").unwrap();
        assert!(!pattern.has_ext_token);
        assert!(pattern.has_original_name_token);

        let metadata = FileMetadata::default();
        let source_path = PathBuf::from("/path/to/test_image.jpg");
        let dest_folder = Path::new("/dest");

        let mut resolver = TokenResolver::new();
        let result = resolver
            .resolve(&pattern, &metadata, &source_path, dest_folder)
            .unwrap();

        assert_eq!(result, "test_image.jpg");
    }

    #[test]
    fn test_original_name_with_ext_token_no_duplication() {
        let pattern = Pattern::parse("{original_name}.{ext}").unwrap();
        assert!(pattern.has_ext_token);
        assert!(pattern.has_original_name_token);

        let metadata = FileMetadata::default();
        let source_path = PathBuf::from("/path/to/test_image.jpg");
        let dest_folder = Path::new("/dest");

        let mut resolver = TokenResolver::new();
        let result = resolver
            .resolve(&pattern, &metadata, &source_path, dest_folder)
            .unwrap();

        // Should not duplicate extension
        assert_eq!(result, "test_image.jpg");
    }

    #[test]
    fn test_original_name_with_no_extension() {
        let pattern = Pattern::parse("{original_name}").unwrap();
        assert!(!pattern.has_ext_token);
        assert!(pattern.has_original_name_token);

        let metadata = FileMetadata::default();
        let source_path = PathBuf::from("/path/to/test_image"); // No extension
        let dest_folder = Path::new("/dest");

        let mut resolver = TokenResolver::new();
        let result = resolver
            .resolve(&pattern, &metadata, &source_path, dest_folder)
            .unwrap();

        assert_eq!(result, "test_image");
    }

    #[test]
    fn test_pattern_without_original_name_unchanged() {
        let pattern = Pattern::parse("{date}_{seq:04d}").unwrap();
        assert!(!pattern.has_original_name_token);
        assert!(!pattern.has_ext_token);

        let metadata = FileMetadata::default();
        let source_path = PathBuf::from("/path/to/test_image.jpg");
        let dest_folder = Path::new("/dest");

        let mut resolver = TokenResolver::new();
        let result = resolver
            .resolve(&pattern, &metadata, &source_path, dest_folder)
            .unwrap();

        // Should just be the sequence number (underscore is not illegal)
        assert_eq!(result, "_0001");
    }
}
