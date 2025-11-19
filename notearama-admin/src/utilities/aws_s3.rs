use aws_sdk_s3::operation::get_object::GetObjectOutput;
use aws_sdk_s3::{primitives::ByteStream, Client as S3ClientInner};
use aws_sdk_s3::config::Credentials;
use aws_config::BehaviorVersion;
use aws_config::meta::region::RegionProviderChain;
use aws_types::region::Region;


use crate::{config_env::{AWS_S3_ACCESS_KEY, AWS_S3_BUCKET, AWS_S3_REGION, AWS_S3_SECRET_KEY}, error::NotearamaWebError};


// STRUCT /////////////////////////////////////////////////////////////////////////////////////////


#[derive(Debug, Clone)]
pub struct S3Client {
  pub client: S3ClientInner,
}


///////////////////////////////////////////////////////////////////////////////////////////////////


// IMPL ///////////////////////////////////////////////////////////////////////////////////////////

impl S3Client {
  pub async fn new() -> Self {
    let creds = Credentials::new(&(*AWS_S3_ACCESS_KEY), &(*AWS_S3_SECRET_KEY), None, None, "environment");
    let region_provider = RegionProviderChain::first_try(Some(Region::new(AWS_S3_REGION.clone())));
    let config = aws_config::defaults(BehaviorVersion::v2025_01_17())
        .region(region_provider)
        .credentials_provider(creds)
        .load()
        .await;

    Self {
      client: S3ClientInner::new(&config),
    }
  }

  pub async fn put_file(&self, file_data: &[u8], fname: &str) -> Result<(), NotearamaWebError> {
    let s3_byte_stream = ByteStream::from(file_data.to_vec());
    self.client
        .put_object()
        .bucket(&(*AWS_S3_BUCKET))
        .key(fname)
        .body(s3_byte_stream)
        .send()
        .await?;

    Ok(())
  }

  pub async fn get_file(&self, filename: &str) -> Result<GetObjectOutput, NotearamaWebError> {
    Ok(self.client
        .get_object()
        .bucket(&(*AWS_S3_BUCKET))
        .key(filename)
        .send()
        .await?)
  }

}


///////////////////////////////////////////////////////////////////////////////////////////////////