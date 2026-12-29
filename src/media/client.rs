use crate::config::R2Config;
use aws_sdk_s3::config::{Credentials, Region, SharedCredentialsProvider};
use aws_sdk_s3::Client;

pub fn client(r2: &R2Config) -> Client {
    let credentials = Credentials::new(
        r2.access_key_id.clone(),
        r2.secret_access_key.clone(),
        None,
        None,
        "r2",
    );
    let conf = aws_sdk_s3::Config::builder()
        .behavior_version_latest()
        .region(Region::new("auto"))
        .endpoint_url(format!(
            "https://{}.r2.cloudflarestorage.com",
            r2.account_id
        ))
        .credentials_provider(SharedCredentialsProvider::new(credentials))
        .force_path_style(true)
        .build();
    Client::from_conf(conf)
}
