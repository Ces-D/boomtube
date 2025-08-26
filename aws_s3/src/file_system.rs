use anyhow::{Result, anyhow, bail, ensure};
use std::{
    ffi::OsString,
    path::{Component, Path},
    str::FromStr,
};

/// Bucket names must follow the format `bucket-base-name--zone-id--x-s3` (for example, `amzn-s3-demo-bucket--usw2-az1--x-s3`). For information about bucket naming restrictions, see [Directory bucket naming rules](https://docs.aws.amazon.com/AmazonS3/latest/userguide/directory-bucket-naming-rules.html) in the Amazon S3 User Guide
pub struct S3Bucket(OsString);

impl S3Bucket {
    pub fn new(name: &str) -> Result<Self> {
        let name = Self::validate_bucket(name)?;
        Ok(S3Bucket(name))
    }

    pub fn name(&self) -> OsString {
        self.0.clone()
    }

    /// Validate bucket name according to AWS rules.
    fn validate_bucket(bucket: &str) -> Result<OsString> {
        ensure!(
            bucket.len() >= 3 && bucket.len() <= 63,
            "Bucket name must be between 3 and 63 characters: {}",
            bucket
        );
        ensure!(
            bucket
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "Bucket name contains invalid characters: {}",
            bucket
        );
        ensure!(
            !bucket.starts_with('-') && !bucket.ends_with('-'),
            "Bucket name cannot start or end with a hyphen: {}",
            bucket
        );
        ensure!(
            !bucket.contains(".."),
            "Bucket name cannot contain consecutive dots: {}",
            bucket
        );
        ensure!(
            bucket.chars().next().unwrap().is_ascii_alphanumeric(),
            "Bucket name must start with a letter or number: {}",
            bucket
        );
        let bucket = OsString::from_str(bucket)
            .map_err(|_| anyhow!("Infallible error when converting bucket name"))?;

        Ok(bucket)
    }
}

#[derive(Debug, Clone)]
pub struct S3FsPath {
    prefix: OsString,
}

impl S3FsPath {
    /// Create a new S3FsPath. Default prefix is `Documents`
    pub fn new(prefix: Option<&str>) -> Result<Self> {
        Ok(Self {
            prefix: match prefix {
                Some(p) => Self::validate_prefix_segment(p)?,
                None => Self::validate_prefix_segment("Documents")?,
            },
        })
    }

    /// Append a path segment to the current path aka prefix.
    pub fn join(&mut self, segment: &str) -> Result<()> {
        let validated_segment = Self::validate_prefix_segment_for_join(segment)?;
        let path = Path::new(&validated_segment);
        let mut parts: Vec<OsString> = Vec::new();
        let mut is_absolute = false;

        // Parse the segment into components like Path::join would
        for comp in path.components() {
            match comp {
                Component::RootDir => {
                    // Start from bucket root (empty prefix)
                    is_absolute = true;
                    parts.clear();
                }
                Component::Prefix(_) => {
                    // Windows-style absolute paths aren't meaningful for S3
                    bail!(
                        "Windows-style absolute paths are not supported for S3: {}",
                        validated_segment.to_string_lossy()
                    );
                }
                Component::CurDir => {
                    // Current directory, no-op like Path::join
                }
                Component::ParentDir => {
                    // Go up one level, remove last part
                    let _ = parts.pop();
                }
                Component::Normal(seg) => {
                    parts.push(seg.to_os_string());
                }
            }
        }

        // Build the final prefix
        if is_absolute {
            // If segment was absolute, replace entire prefix
            if parts.is_empty() {
                self.prefix = OsString::from("");
            } else {
                // Manually join the parts with "/"
                let mut result = OsString::new();
                for (i, part) in parts.iter().enumerate() {
                    if i > 0 {
                        result.push("/");
                    }
                    result.push(part);
                }
                self.prefix = result;
            }
        } else {
            // If segment was relative, append to current prefix
            if self.prefix.is_empty() {
                self.prefix = validated_segment;
            } else {
                let mut new_prefix = self.prefix.clone();
                new_prefix.push("/");
                new_prefix.push(&validated_segment);
                self.prefix = new_prefix;
            }
        }

        Ok(())
    }

    /// Get the current prefix/path
    pub fn prefix(&self) -> &OsString {
        &self.prefix
    }

    /// Get the full S3 path as a string (bucket/prefix)
    pub fn as_s3_path(&self, bucket: &S3Bucket) -> String {
        if self.prefix.is_empty() {
            bucket.name().to_string_lossy().to_string()
        } else {
            format!(
                "{}/{}",
                bucket.name().to_string_lossy(),
                self.prefix.to_string_lossy()
            )
        }
    }

    fn validate_prefix_segment(prefix: &str) -> Result<OsString> {
        if prefix.is_empty() {
            return Ok(OsString::new());
        }
        ensure!(
            !prefix.contains('/') && !prefix.contains('\\'),
            "Prefix segment cannot contain slashes: {}",
            prefix
        );
        ensure!(
            !prefix.contains(".."),
            "Prefix segment cannot contain '..': {}",
            prefix
        );
        ensure!(
            prefix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '='),
            "Prefix segment contains invalid characters (only a-z, 0-9, '-', '_', '=' allowed): {}",
            prefix
        );
        OsString::from_str(prefix)
            .map_err(|_| anyhow!("Infallible error when converting prefix segment"))
    }

    fn validate_prefix_segment_for_join(prefix: &str) -> Result<OsString> {
        ensure!(!prefix.is_empty(), "Prefix segment cannot be empty");
        ensure!(
            !prefix.contains('/') && !prefix.contains('\\'),
            "Prefix segment cannot contain slashes: {}",
            prefix
        );
        ensure!(
            !prefix.contains(".."),
            "Prefix segment cannot contain '..': {}",
            prefix
        );
        ensure!(
            prefix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '='),
            "Prefix segment contains invalid characters (only a-z, 0-9, '-', '_', '=' allowed): {}",
            prefix
        );
        OsString::from_str(prefix)
            .map_err(|_| anyhow!("Infallible error when converting prefix segment"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_join_basic() {
        let mut path = S3FsPath::new(Some("docs")).unwrap();
        path.join("subfolder").unwrap();
        assert_eq!(path.prefix().to_string_lossy(), "docs/subfolder");
    }

    #[test]
    fn test_join_multiple_segments() {
        let mut path = S3FsPath::new(Some("root")).unwrap();
        path.join("level1").unwrap();
        path.join("level2").unwrap();
        assert_eq!(path.prefix().to_string_lossy(), "root/level1/level2");
    }

    #[test]
    fn test_join_validation_fails() {
        let mut path = S3FsPath::new(Some("docs")).unwrap();

        // Test invalid characters
        assert!(path.join("folder/with/slash").is_err());
        assert!(path.join("folder\\with\\backslash").is_err());
        assert!(path.join("folder..parent").is_err());
        assert!(path.join("folder@invalid").is_err());
    }

    #[test]
    fn test_join_valid_characters() {
        let mut path = S3FsPath::new(Some("docs")).unwrap();

        // Test valid characters
        path.join("folder-with-dashes").unwrap();
        assert_eq!(path.prefix().to_string_lossy(), "docs/folder-with-dashes");

        path.join("folder_with_underscores").unwrap();
        assert_eq!(
            path.prefix().to_string_lossy(),
            "docs/folder-with-dashes/folder_with_underscores"
        );

        path.join("folder123=value").unwrap();
        assert_eq!(
            path.prefix().to_string_lossy(),
            "docs/folder-with-dashes/folder_with_underscores/folder123=value"
        );
    }

    #[test]
    fn test_as_s3_path() {
        let mut path = S3FsPath::new(Some("docs")).unwrap();
        path.join("folder").unwrap();
        assert_eq!(
            path.as_s3_path(&S3Bucket::new("test-bucket").unwrap()),
            "test-bucket/docs/folder"
        );
    }

    #[test]
    fn test_getters() {
        let path = S3FsPath::new(Some("docs")).unwrap();
        assert_eq!(path.prefix().to_string_lossy(), "docs");
    }

    #[test]
    fn test_join_example_usage() {
        // Example demonstrating the join function behavior
        let mut path = S3FsPath::new(Some("documents")).unwrap();
        let bucket = S3Bucket::new("my-bucket").unwrap();
        println!("Initial path: {}", path.as_s3_path(&bucket));

        // Join behaves like Path::join - appending segments
        path.join("projects").unwrap();
        assert_eq!(path.as_s3_path(&bucket), "my-bucket/documents/projects");

        path.join("rust-project").unwrap();
        assert_eq!(
            path.as_s3_path(&bucket),
            "my-bucket/documents/projects/rust-project"
        );

        // Validation ensures only safe characters are used
        assert!(path.join("invalid/path").is_err());
        assert!(path.join("").is_err());

        // But valid characters like dashes, underscores, and equals work
        path.join("config-file_v1=latest").unwrap();
        assert_eq!(
            path.as_s3_path(&bucket),
            "my-bucket/documents/projects/rust-project/config-file_v1=latest"
        );
    }
}
