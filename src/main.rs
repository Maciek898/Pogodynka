use serde::Deserialize;


#[derive(Deserialize, Debug)]
struct WeatherResponse {
    current_weather: CurrentWeather,
}

#[derive(Deserialize, Debug)]
struct CurrentWeather {
    temperature: f64,
    windspeed: f64,
    weathercode: u8,
}

fn describe_weather(code: u8) -> &'static str {
    match code {
        0 => "Czyste niebo",
        1..=3 => "Częściowe zachmurzenie",
        45 | 48 => "Mgła",
        51..=57 => "Mżawka",
        61..=67 => "Deszcz",
        71..=77 => "Opady śniegu",
        80..=82 => "Przelotne opady deszczu",
        95..=99 => "Burza",
        _ => "Nieznane warunki",
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    //Szczecina
    let url = "https://api.open-meteo.com/v1/forecast?latitude=53.4285&longitude=14.5528&current_weather=true";

    println!("Łączenie z API Open-Meteo...");
    
    let response = reqwest::get(url)
        .await?
        .json::<WeatherResponse>()
        .await?;

    println!("\n===============================");
    println!("  AKTUALNA POGODA - SZCZECIN   ");
    println!("===============================");
    println!("Temperatura : {}°C", response.current_weather.temperature);
    println!("Wiatr       : {} km/h", response.current_weather.windspeed);
    println!("Warunki     : {}", describe_weather(response.current_weather.weathercode));
    println!("===============================\n");

    Ok(())
}