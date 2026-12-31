#include <WiFi.h>
#include <HTTPClient.h>
#include <Wire.h>
#include <Adafruit_GFX.h>
#include <Adafruit_SSD1306.h>
#include <DHT.h>
#include <BH1750.h>

const char* WIFI_NAME = "YOUR_WIFI";
const char* WIFI_PASSWORD = "YOUR_PASSWORD";
const char* ENDPOINT = "http://192.168.1.10:8000/api/readings";
const int DRY = 3000, WET = 1400; // calibrate for your probe
DHT dht(4, DHT22);
BH1750 lux;
Adafruit_SSD1306 screen(128, 64, &Wire, -1);

void setup() {
  Serial.begin(115200);
  Wire.begin(21, 22);
  dht.begin();
  lux.begin();
  screen.begin(SSD1306_SWITCHCAPVCC, 0x3C);
  WiFi.begin(WIFI_NAME, WIFI_PASSWORD);
}
void loop() {
  float t = dht.readTemperature(), h = dht.readHumidity();
  float l = lux.readLightLevel();
  int m = constrain(map(analogRead(34), DRY, WET, 0, 100), 0, 100);
  if (!isnan(t) && !isnan(h) && l >= 0) {
    const char* advice = m < 30 ? "Water plant" : l < 500 ? "Needs light" : t > 30 ? "Too hot" : t < 15 ? "Too cold" : "Plant OK";
    screen.clearDisplay();
    screen.setTextColor(SSD1306_WHITE);
    screen.setTextSize(2); screen.setCursor(0,0); screen.printf("Soil %d%%", m);
    screen.setTextSize(1); screen.setCursor(0,23); screen.printf("%.1f C  %.0f lx", t,l);
    screen.setCursor(0,37); screen.printf("Air %.0f%%",h);
    screen.setCursor(0,51); screen.print(advice); screen.display();
    if (WiFi.status() == WL_CONNECTED) {
      HTTPClient http;
      http.begin(ENDPOINT);
      http.addHeader("Content-Type","application/json");
      char body[160];
      snprintf(body,sizeof(body),"{\"moisture\":%d,\"temperature\":%.1f,\"humidity\":%.1f,\"light\":%.1f}",m,t,h,l);
      Serial.println(http.POST(String(body)));
      http.end();
    }
  }
  delay(60000);
}
