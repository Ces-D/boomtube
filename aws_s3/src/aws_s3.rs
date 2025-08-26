pub mod file_system;

use crate::file_system::{S3Bucket, S3FsPath};
use anyhow::{Context, Result};
use aws_config::{meta::region::RegionProviderChain, AppName};
use aws_sdk_s3::{
    operation::list_objects::ListObjectsOutput,
    types::{CreateBucketConfiguration, LocationInfo, Tag},
    Client,
};
use boomtube_config::PROJECT_NAME;
use std::ffi::OsString;

pub struct S3Client {
    pub client: Client,
    bucket: S3Bucket,
}

impl S3Client {
    pub async fn new() -> Result<Self> {
        let config = aws_config::from_env()
            .app_name(
                AppName::new(boomtube_config::PROJECT_NAME).expect("Failed to create app name"),
            )
            .region(RegionProviderChain::first_try(
                boomtube_config::config().region,
            ))
            .profile_name(boomtube_config::config().aws_profile)
            .load()
            .await;
        let client = Client::new(&config);
        let bucket = S3Bucket::new(boomtube_config::config().bucket_name().as_str())?;
        Ok(Self { client, bucket })
    }

    pub async fn create_bucket(&self) -> Result<()> {
        let user_buckets = self
            .client
            .list_buckets()
            .send()
            .await
            .with_context(|| "List buckets failing for some reason")?;

        if user_buckets.buckets.is_none() {
            let bucket = self
                .client
                .create_bucket()
                .bucket(boomtube_config::config().bucket_name())
                .create_bucket_configuration(
                    CreateBucketConfiguration::builder()
                        .location(
                            LocationInfo::builder()
                                .r#type(aws_sdk_s3::types::LocationType::AvailabilityZone)
                                .name(boomtube_config::config().location)
                                .build(),
                        )
                        .set_tags(Some(vec![
                            Tag::builder()
                                .key("owner")
                                .value(boomtube_config::config().owner)
                                .build()
                                .unwrap(),
                            Tag::builder()
                                .key("project")
                                .value(PROJECT_NAME)
                                .build()
                                .unwrap(),
                            Tag::builder()
                                .key("environment")
                                .value(boomtube_config::config().environment())
                                .build()
                                .unwrap(),
                        ]))
                        .build(),
                )
                .send()
                .await
                .with_context(|| "Failed to create bucket")?;
            println!("Created bucket ARN: {:?}", bucket.bucket_arn);
            Ok(())
        } else {
            Ok(())
        }
    }

    pub async fn list_objects(&self, prefix: OsString) -> Result<ListObjectsOutput> {
        let path = S3FsPath::new(prefix.to_str())?;
        let objects = self
            .client
            .list_objects()
            .bucket(self.bucket.name().to_string_lossy())
            .prefix(path.prefix().to_string_lossy())
            .send()
            .await
            .with_context(|| {
                format!(
                    "Failed to request list objects {}",
                    path.as_s3_path(&self.bucket)
                )
            })?;
        Ok(objects)
    }
}
