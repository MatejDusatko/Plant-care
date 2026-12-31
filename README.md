# Plant Care

Monitor pokojové rostliny s webovým přehledem, upozorněními a displejem OLED.

## Spuštění
Vyžaduje Python 3. Spusť `python3 server.py` a otevři http://localhost:8000.
Tlačítko Ukázková měření zobrazí simulaci. Oznámení fungují při otevřené stránce po povolení prohlížečem (localhost nebo HTTPS). Data se ukládají do plant.sqlite3.

## Zařízení
ESP32 (klasická deska), kapacitní analogová sonda půdy, DHT22, BH1750 a OLED SSD1306 128×64 I2C. Napájej dle specifikace modulů, společná zem GND. Sonda OUT → GPIO34, DHT22 DATA → GPIO4, SDA displeje i BH1750 → GPIO21, SCL → GPIO22. I2C moduly používej s logikou 3,3 V. DHT22 bez modulu potřebuje pull-up dle datasheetu.

V Arduino IDE nainstaluj podporu ESP32 a knihovny Adafruit GFX, Adafruit SSD1306, DHT sensor library a BH1750. Otevři firmware/plant.ino, nastav Wi-Fi a IP počítače se serverem. Kalibruj DRY a WET podle odečtů sondy v suché a mokré půdě. Zařízení posílá měření každou minutu. Používej v důvěryhodné lokální síti.

## Kryt
hardware/enclosure.scad je parametrický návrh pro OpenSCAD. Vyber part base nebo lid a exportuj STL. Rozměry jsou výchozí. Před tiskem změř desku, OLED a konektory a uprav výřezy i uchycení. Sondu umísti mimo kryt do půdy, světelný senzor musí mít volný výhled a DHT22 přístup vzduchu.

## Doporučení
Výchozí hranice jsou orientační pro pokojové rostliny. Vlhkost pod 30 %, světlo pod 500 lx a teplota mimo 15–30 °C vyvolají doporučení. Hodnoty uprav podle druhu rostliny v server.py, web/app.js a firmware/plant.ino.
