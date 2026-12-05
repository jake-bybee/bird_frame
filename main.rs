mod api;
use api::fetch_data;

fn main() {
    match fetch_data() {
        Ok(birds) => {
            for b in birds {
                println!("{} | {} | {} | {}, {}", b.species_code, b.com_name, b.obs_dt, b.lat, b.lng);
            }
        }
        Err(e) => eprintln!("Error fetching data: {e}"),
    }
}