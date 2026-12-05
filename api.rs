#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bird {
    pub species_code: String,
    pub com_name: String,
    pub obs_dt: String,
    pub lat: f64,
    pub lng: f64,
}

pub fn fetch_data() -> Result<Vec<Bird>, Box<dyn std::error::Error>> {
    let key = std::env::var("EBIRD_KEY")?;
    let url = "https://api.ebird.org/v2/data/obs/geo/recent?lat=40.4249&lng=-111.7675&dist=10&back=14";

    let birds: Vec<Bird> = ureq::get(url)
        .set("X-eBirdApiToken", &key)
        .call()?
        .into_json()?;

    Ok(birds.into_iter().take(5).collect())
}