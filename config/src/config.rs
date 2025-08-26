use std::sync::OnceLock;

pub const PROJECT_NAME: &'static str = "boomtube";

/// Do not call this directly. Instead call the `config` method
#[derive(serde::Deserialize)]
pub struct Config {
    /// Owner of the AWS resources, used for tagging
    pub owner: &'static str,
    /// Regions of the AWS resources
    pub region: &'static str,
    /// AZ of the AWS resources
    pub location: &'static str,
    /// Name of the aws profile in your `~/.aws/config`
    pub aws_profile: &'static str,
    /// Custom extension to the name of the AWS S3 bucket
    bucket_name: &'static str,
    /// A flag for dev vs prod
    dev_mode: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            owner: PROJECT_NAME,
            region: "us-east-1",
            location: "use1-az1",
            aws_profile: "boomtube-manager-useast1",
            bucket_name: "cloud-fs-storage",
            dev_mode: true,
        }
    }
}

impl Config {
    /// S3 bucket name; always prefixed with project_name
    pub fn bucket_name(&self) -> String {
        format!(
            "{}-{}-{}--{}--x-s3",
            PROJECT_NAME,
            self.environment(),
            self.bucket_name,
            self.location
        )
    }

    pub fn environment(&self) -> &'static str {
        match self.dev_mode {
            true => "dev",
            false => "prod",
        }
    }
}

static CONFIG: OnceLock<Config> = OnceLock::new();

// TODO: Configure this to be loaded from a dynamic source aka ENV
/// Config for the application
pub fn config() -> &'static Config {
    CONFIG.get_or_init(|| Config::default())
}
