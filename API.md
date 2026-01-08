# Air Quality API Documentation

Base URL: `http://localhost:<port>` (Default port: 3000)

## Endpoints

### 1. Get Air Quality
Fetch real-time air quality data for a specific location.

- **URL**: `/air`
- **Method**: `GET`
- **Query Parameters**:
  - `location` (Required): The name of the city (e.g., "Beijing", "London") or QWeather Location ID.

#### Success Response
**Code**: `200 OK`
**Content**:
```json
{
  "success": true,
  "data": {
    "location_id": "101010100",
    "us_aqi": 53.0,
    "us_level": "2",
    "us_category": "Good",
    "primary_pollutant": "PM2.5"
  },
  "error": null
}
```

#### Error Response
**Code**: `200 OK` (Application logic error)
**Content**:
```json
{
  "success": false,
  "data": null,
  "error": "未找到匹配的城市"
}
```

### 2. Get Real-time Weather
Fetch real-time grid weather data (temperature, wind, etc.) for a specific location.

- **URL**: `/weather`
- **Method**: `GET`
- **Query Parameters**:
  - `location` (Required): The name of the city (e.g., "Beijing") or QWeather Location ID. The API will automatically resolve this to coordinates.

#### Success Response
**Code**: `200 OK`
**Content**:
```json
{
  "success": true,
  "data": {
    "obsTime": "2021-12-16T10:00+00:00",
    "temp": "25",
    "icon": "100",
    "text": "Sunny",
    "wind360": "180",
    "windDir": "South",
    "windScale": "3",
    "windSpeed": "15",
    "humidity": "45",
    "precip": "0.0",
    "pressure": "1012",
    "cloud": "10",
    "dew": "12"
  },
  "error": null
}
```

### 3. Get Sports Suitability
Assess whether current weather and air quality conditions are suitable for outdoor sports (Cycling, Running).

- **URL**: `/sports`
- **Method**: `GET`
- **Query Parameters**:
  - `location` (Required): The name of the city (e.g., "Beijing") or QWeather Location ID.

#### Success Response
**Code**: `200 OK`
**Content**:
```json
{
  "success": true,
  "data": [
    {
      "sport": "骑自行车",
      "suitable": true,
      "reasons": ["天气条件理想，适合运动"]
    },
    {
      "sport": "跑步",
      "suitable": false,
      "reasons": ["温度过高 (18.0°C, 建议 ≤15°C)"]
    }
  ],
  "error": null
}
```

#### Suitability Rules

**Cycling** (骑自行车):
- AQI: ≤ 100 (Good/Moderate)
- Temperature: 10°C - 27°C
- Wind Speed: ≤ 32 km/h
- Precipitation: 0 mm

**Running** (跑步):
- AQI: ≤ 100 (Good/Moderate)
- Temperature: 5°C - 15°C
- Wind Speed: ≤ 24 km/h
- Precipitation: 0 mm

## Internal Rust Documentation
To generate and view the internal code documentation:
```bash
cargo doc --open
```
