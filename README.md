# Air Quality API

A Rust-based API service that retrieves real-time air quality data using the QWeather (HeFeng Weather) API.

## Features

- **Proxy Service**: Acts as a middleware between your client and QWeather services.
- **JWT Authentication**: Handles QWeather API authentication using JWT (EdDSA) automatically.
- **Location Lookup**: Supports looking up cities by name or ID.
- **Standardized Response**: Returns simplified and standardized air quality data (including US EPA standards).
- **Robust Error Handling**: Uses strictly typed custom errors for better debugging and reliability.

## Prerequisites

- **Rust**: Edition 2021 or later.
- **QWeather Account**: You need a developer account at [QWeather](https://www.qweather.com/) (formerly HeFeng Weather) to obtain API credentials.

## Installation

1.  Clone the repository:
    ```bash
    git clone https://github.com/yourusername/air_quality.git
    cd air_quality
    ```

2.  Build the project:
    ```bash
    cargo build --release
    ```

## Configuration

1.  Copy the example configuration file:
    ```bash
    cp config.toml.example config.toml
    ```

2.  Edit `config.toml` with your QWeather credentials:
    ```toml
    [qweather]
    public_id = "YOUR_PROJECT_ID"
    key_id = "YOUR_KEY_ID"
    private_key = "/path/to/your/private_key.pem" # Or paste the key content directly
    api_host = "devapi.qweather.com" # Use api.qweather.com for commercial plans
    geo_host = "geoapi.qweather.com"

    [server]
    port = 3000
    ```

## Usage

1.  Run the server:
    ```bash
    cargo run
    ```

2.  Query air quality data:
    ```bash
    curl "http://localhost:3000/air?location=Beijing"
    ```

    **Response Example:**
    ```json
    {
      "success": true,
      "data": {
        "location_id": "101010100",
        "us_aqi": 45.0,
        "us_level": "1",
        "us_category": "Good",
        "primary_pollutant": "PM2.5"
      }
    }
    ```

## Development

- **Run Tests**:
  ```bash
  cargo test
  ```

- **Lint Code**:
  ```bash
  cargo clippy
  ```

- **Format Code**:
  ```bash
  cargo fmt
  ```

