# Plant Care

A local plant monitoring system with a Rust server, a browser dashboard, and an ESP32 sensor unit with a small OLED display.

## Features

- View soil moisture, temperature, air humidity, and light levels.
- Get care suggestions and browser notifications.
- Review recent soil moisture readings on a chart.
- Store measurements in SQLite.
- Try the dashboard with sample data before connecting hardware.
- Customize a printable enclosure in OpenSCAD.

## Quick start

Install Rust and Cargo, then run from the repository root.

```sh
cargo run --release
```

Open [http://localhost:8000](http://localhost:8000). Select **Sample readings** to explore the dashboard without a sensor.

Browser notifications require permission and an open page. They work on localhost or HTTPS.

The server stores data in `plant.sqlite3` by default. Set `PLANT_DB` to use another path. The server listens on port 8000 on all network interfaces so the ESP32 can connect over your local network. Use it on a trusted local network.

## Hardware

| Component | Purpose | Connection to a classic ESP32 |
| --- | --- | --- |
| Capacitive soil moisture probe | Soil moisture | Analog output → GPIO34 |
| DHT22 | Temperature and air humidity | DATA → GPIO4 |
| BH1750 | Light level | SDA → GPIO21, SCL → GPIO22 |
| SSD1306 OLED, 128×64 | Local display | SDA → GPIO21, SCL → GPIO22 |

Connect all grounds together. Follow the specifications of your modules for power and use 3.3 V I²C logic. A bare DHT22 needs a pull-up resistor as specified in its datasheet.

### Set up the ESP32

1. Install ESP32 board support in Arduino IDE.
2. Install Adafruit GFX, Adafruit SSD1306, DHT sensor library, and BH1750.
3. Open `firmware/plant.ino` and set `WIFI_NAME`, `WIFI_PASSWORD`, and `ENDPOINT`. The endpoint should point to the server's local IP address, for example `http://192.168.1.10:8000/api/readings`.
4. Calibrate `DRY` and `WET` using probe readings in dry and wet soil.
5. Upload the sketch. The device sends a reading once per minute and displays the current status on the OLED.

## 3D enclosure

Open `hardware/enclosure.scad` in OpenSCAD. Set `part` to `base` or `lid`, render, and export each part as STL. Use `assembly` to preview the concept.

The dimensions are a starting point. Measure your board, display, and connectors before printing, then adjust the cutouts and mounting points. Keep the soil probe outside the enclosure and provide airflow and light access for the sensors.

## Care recommendations

The default rules suggest watering below 30% soil moisture, more light below 500 lx, and checking temperature outside 15–30 °C. These are starting points for indoor plants. Adjust the thresholds for your species in `src/main.rs`, `web/app.js`, and `firmware/plant.ino`.

## API

| Method | Path | Description |
| --- | --- | --- |
| GET | `/api/readings` | Returns up to 100 recent readings, newest first. |
| POST | `/api/readings` | Stores a reading and returns care suggestions. |

Example request body with `Content-Type: application/json`.

```json
{
  "moisture": 42,
  "temperature": 23.5,
  "humidity": 55,
  "light": 740
}
```

## Development

```sh
cargo test --locked
cargo fmt --check
```

The server is written in Rust. The dashboard uses HTML, CSS, and JavaScript. The ESP32 sketch uses Arduino C++, and the enclosure uses OpenSCAD.

## AI assistance

AI tools were used for some parts of this repository, including documentation or code. I apologize for not making that clear earlier.
