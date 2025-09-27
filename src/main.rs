use colored::*;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct WeatherData {
    #[serde(rename = "current_condition")]
    current_condition: Vec<CurrentCondition>,
    #[serde(rename = "nearest_area")]
    nearest_area: Vec<NearestArea>,
    weather: Vec<DailyForecast>,
}

#[derive(Deserialize, Debug)]
struct CurrentCondition {
    #[serde(rename = "FeelsLikeC")]
    feels_like_c: String,
    #[serde(rename = "temp_C")]
    temp_c: String,
    humidity: String,
    #[serde(rename = "windspeedKmph")]
    wind_speed_kmph: String,
    #[serde(rename = "weatherDesc")]
    weather_desc: Vec<ValueWrapper>,
    #[serde(rename = "weatherCode")]
    weather_code: String,
}

#[derive(Deserialize, Debug)]
struct DailyForecast {
    #[serde(rename = "maxtempC")]
    max_temp_c: String,
    #[serde(rename = "mintempC")]
    min_temp_c: String,
    astronomy: Vec<Astronomy>,
    hourly: Vec<HourlyForecast>,
}

#[derive(Deserialize, Debug)]
struct HourlyForecast {
    #[serde(rename = "weatherDesc")]
    weather_desc: Vec<ValueWrapper>,
    #[serde(rename = "tempC")]
    temp_c: String,
    time: String,
}

#[derive(Deserialize, Debug)]
struct Astronomy {
    sunrise: String,
    sunset: String,
}

#[derive(Deserialize, Debug)]
struct NearestArea {
    #[serde(rename = "areaName")]
    area_name: Vec<ValueWrapper>,
    country: Vec<ValueWrapper>,
}

#[derive(Deserialize, Debug)]
struct ValueWrapper {
    value: String,
}

async fn fetch_weather_data(location: &str) -> Result<WeatherData, Box<dyn std::error::Error>> {
    let url = format!("https://wttr.in/{}?format=j1", location);
    let response = reqwest::get(&url).await?.json::<WeatherData>().await?;
    Ok(response)
}

fn get_weather_icon(weather_code: &str) -> &'static str {
    match weather_code.parse::<u16>().unwrap_or(0) {
        // Sunny / Clear
        113 => "☀️",
        // Cloudy
        116 | 119 => "☁️",
        // Overcast
        122 => "🌥️",
        // Rain
        176 | 263..=314 | 353..=359 => "🌧️",
        // Snow
        179 | 182 | 323..=338 | 368..=371 => "❄️",
        // Thunder
        386..=395 => "⛈️",
        // Fog
        143 | 248 | 260 => "🌫️",
        _ => " ",
    }
}

fn display_weather(data: &WeatherData) {
    let current = &data.current_condition[0];
    let area = &data.nearest_area[0];
    let today = &data.weather[0];

    let location_str = format!(
        "{}, {}",
        area.area_name[0].value, area.country[0].value
    );
    println!("\n{}", "=".repeat(location_str.len() + 4).bright_blue());
    println!("  {}  ", location_str.bold().white());
    println!("{}\n", "=".repeat(location_str.len() + 4).bright_blue());

    let icon = get_weather_icon(&current.weather_code);
    let temp_str = format!("{}°C", current.temp_c).bold();
    let desc_str = &current.weather_desc[0].value;

    println!("{} Now: {} {}", icon, temp_str.cyan(), desc_str.italic());
    println!(
        "   Feels like: {}°C, Humidity: {}%, Wind: {} km/h\n",
        current.feels_like_c.bright_yellow(),
        current.humidity.bright_blue(),
        current.wind_speed_kmph.bright_green()
    );

    println!(
        "{} Today: Max {}°C / Min {}°C",
        "📅".bold(),
        today.max_temp_c.bright_red(),
        today.min_temp_c.bright_blue()
    );
    println!(
        "{} Sunrise: {} / Sunset: {}\n",
        "🌅".bold(),
        today.astronomy[0].sunrise.green(),
        today.astronomy[0].sunset.purple()
    );

    println!("{}", "--- Hourly Forecast ---".bold().underline());
    for hour in &today.hourly {
        let time = hour.time.parse::<i32>().unwrap_or(0);
        if time % 300 == 0 && time > 0 {
            let formatted_time = format!("{:0>4}", time);
            let display_time = format!("{}:{}", &formatted_time[0..2], &formatted_time[2..4]);
            println!(
                "  {:<10} | {:<5}°C | {}",
                display_time.dimmed(),
                hour.temp_c.yellow(),
                hour.weather_desc[0].value.italic()
            );
        }
    }
}

#[tokio::main]
async fn main() {
    let location = "Lisbon";

    println!("{} Fetching weather for {}...", "⏳".yellow(), location.bold());

    match fetch_weather_data(location).await {
        Ok(data) => {
            display_weather(&data);
        }
        Err(e) => {
            eprintln!(
                "{}{}",
                "Error: ".red().bold(),
                "Could not fetch weather data. Check your connection or the location name."
                    .red()
            );
            eprintln!("{}", e.to_string().dimmed());
        }
    }
}