use bytes::Bytes;
use object_store::aws::AmazonS3Builder;
use object_store::{Attribute, AttributeValue, Attributes, ObjectStore, PutOptions, path::Path};
use std::borrow::Cow;

#[tokio::main]
async fn main() {
    // Define both endpoints to test
    let endpoints = vec![
        ("lakeFS", "http://localhost:8000"),
        ("minio", "http://localhost:9000"),
    ];

    for (name, endpoint) in endpoints {
        println!("Testing endpoint: {name} -> {endpoint}");

        let store = AmazonS3Builder::new()
            .with_endpoint(endpoint)
            .with_bucket_name("test")
            .with_access_key_id("minioadmin")
            .with_secret_access_key("minioadmin")
            .with_allow_http(true)
            .build()
            .expect("Failed to build S3 store");

        let path = Path::from("main/example.txt");
        let content = Bytes::from("hello world");

        let mut put_options = PutOptions::default();
        let mut attributes = Attributes::new();
        attributes.insert(
            Attribute::Metadata(Cow::Borrowed("foo")),
            AttributeValue::from("hello  world"),
        );
        put_options.attributes = attributes.clone();

        match store
            .put_opts(&path, content.clone().into(), put_options)
            .await
        {
            Ok(_) => println!("Uploaded to {name} with metadata {:?}", attributes),
            Err(err) => {
                eprintln!("❌ Failed to upload to {name}: {err:#?}");
                continue;
            }
        }
        match store.get(&path).await {
            Ok(obj) => {
                println!("Retrieved from {name}: {:?}", obj.attributes);
            }
            Err(err) => {
                eprintln!("❌ Error reading from {name}: {err:#?}");
            }
        }
    }
}
