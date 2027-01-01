#include <WiFi.h>
#include <HTTPClient.h>
#include <Wire.h>
#include <SensirionI2cScd4x.h>
#include <BH1750.h>
#include <Adafruit_GFX.h>
#include <Adafruit_SSD1306.h>

const char* WIFI_NAME = "YOUR_WIFI";
const char* WIFI_PASSWORD = "YOUR_PASSWORD";
const char* ENDPOINT = "http://192.168.1.10:8083/api/readings";
SensirionI2cScd4x scd;
BH1750 lightMeter;
Adafruit_SSD1306 display(128, 64, &Wire, -1);
bool displayReady = false;

void setup() {
  Serial.begin(115200);
  Wire.begin(21, 22);
  scd.begin(Wire, SCD41_I2C_ADDR_62);
  scd.wakeUp();
  scd.stopPeriodicMeasurement();
  if (scd.startPeriodicMeasurement() != 0) { Serial.println("SCD4x start failed"); while (true) delay(1000); }
  lightMeter.begin();
  displayReady = display.begin(SSD1306_SWITCHCAPVCC, 0x3C);
  WiFi.begin(WIFI_NAME, WIFI_PASSWORD);
}
void loop() {
  bool ready = false;
  if (scd.getDataReadyStatus(ready) == 0 && ready) {
    uint16_t co2 = 0;
    float t = 0, h = 0;
    if (scd.readMeasurement(co2, t, h) != 0 || co2 == 0) { delay(1000); return; }
    float lux = lightMeter.readLightLevel();
    if (lux >= 0) {
      if (displayReady) {
        display.clearDisplay(); display.setTextColor(SSD1306_WHITE);
        display.setTextSize(2); display.setCursor(0,0); display.printf("%u ppm",co2);
        display.setTextSize(1); display.setCursor(0,24); display.printf("%.1f C  %.1f%%",t,h);
        display.setCursor(0,40); display.printf("%.0f lx",lux); display.display();
      }
      if (WiFi.status() == WL_CONNECTED) {
        HTTPClient http; http.begin(ENDPOINT); http.addHeader("Content-Type","application/json");
        char body[160];
        snprintf(body,sizeof(body),"{\"temperature\":%.1f,\"humidity\":%.1f,\"co2\":%u,\"light\":%.1f}",t,h,co2,lux);
        Serial.println(http.POST(String(body))); http.end();
      }
    }
  }
  delay(1000);
}
