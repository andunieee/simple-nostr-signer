#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct LocalData {
    pub secret_key: SecretKey,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum SecretKey {
    #[serde(rename = "empty")]
    Empty,

    #[serde(rename = "plain")]
    Plain(ritual::SecretKey),

    #[serde(rename = "encrypted")]
    Encrypted(String),
}

pub fn get_local_data() -> Result<LocalData, anyhow::Error> {
    let reader = std::io::BufReader::new(std::fs::File::open(get_local_data_path())?);
    Ok(serde_json::from_reader(reader)?)
}

pub fn set_local_data(sk: SecretKey) -> Result<(), anyhow::Error> {
    let path = get_local_data_path();
    let file = std::fs::File::open(&path)
        .or_else(|err| {
            if err.kind() == std::io::ErrorKind::NotFound {
                path.parent().map(std::fs::create_dir_all);
                std::fs::File::create_new(path)
            } else {
                Err(err)
            }
        })
        .or_else(|err| Err(err))?;
    let writer = std::io::BufWriter::new(file);
    serde_json::to_writer(writer, &LocalData { secret_key: sk })?;
    Ok(())
}

pub fn clear_local_data() -> Result<(), anyhow::Error> {
    let path = get_local_data_path();
    Ok(std::fs::remove_file(path)?)
}

fn get_local_data_path() -> std::path::PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("simple-nostr-signer")
        .join("main.json")
}
