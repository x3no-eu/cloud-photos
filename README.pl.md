![Cloud Photos](docs/cloud-photos/header.svg)

[English](README.md) · [Plan rozwoju](ROADMAP.md) · [Jak pomóc](CONTRIBUTING.md) · [Historia zmian](CHANGELOG.md)

# Cloud Photos

Cloud Photos to lokalna galeria zdjęć i filmów z interfejsem inspirowanym aplikacją Zdjęcia w macOS. Projekt jest niezależnym forkiem [Lap 0.4.1](https://github.com/julyx10/lap/tree/v0.4.1), którego autorem jest [julyx10](https://github.com/julyx10) wraz ze społecznością.

**[Pobierz 0.4.4 na Maca z Apple Silicon · ZIP](https://github.com/x3no-eu/cloud-photos/releases/download/cloud-photos-0.4.4/Cloud-Photos-0.4.4-macOS-arm64.zip)** · [Opis wydania i suma SHA-256](https://github.com/x3no-eu/cloud-photos/releases/tag/cloud-photos-0.4.4)

Rozpakuj ZIP i przeciągnij Cloud Photos do folderu Aplikacje. Pakiet ma podpis lokalny i nie przeszedł notaryzacji Apple. Gatekeeper może zablokować pierwsze uruchomienie. Publiczna paczka nie zawiera modeli InsightFace, więc rozpoznawanie twarzy jest niedostępne.

![Ciemna galeria z panelem informacji o zdjęciu](docs/cloud-photos/details.jpg)

<details>
<summary>Jasny motyw i angielski interfejs</summary>

![Jasna galeria z siatką zdjęć](docs/cloud-photos/gallery.jpg)

</details>

*Zrzuty pochodzą z przeglądarkowej wersji demonstracyjnej interfejsu 0.4.4. Wszystkie 16 zdjęć wygenerowano przy użyciu AI. Metadane są fikcyjne.*

[Instrukcja kompilacji](README.md#build-on-macos) · Wersje dla Maców Intel i Windows wymagają sprawdzenia. Android jest w planach.

## Jak korzystać z galerii

- **Biblioteka** — dodaj folder jako album. Zdjęcia pozostaną na swoim miejscu. Możesz przeglądać je według dat, zmieniać rozmiar miniaturek, wyszukiwać podobne kadry i sprawdzać metadane.
- **Szybki podgląd** — zaznacz zdjęcia w Finderze i wybierz **Otwórz w programie → Cloud Photos**. Strzałki zmieniają zdjęcie, dwuklik przełącza między dopasowaniem i skalą 100%, a Esc zamyka podgląd. Pliki otwarte w ten sposób nie trafiają automatycznie do albumu.
- **Ustawienia** — interfejs uruchamia się po polsku. Język możesz zmienić w ustawieniach. Katalog i preferencje są oddzielone od Lap.

## Zdjęcia z telefonu przez Syncthing

Syncthing przesyła pliki między urządzeniami. Cloud Photos wyświetla lokalną zawartość folderu. Aplikacja nie wymaga logowania do iCloud.

Jeśli Syncthing synchronizuje cały folder Obrazki (`~/Pictures`), zamknij aplikację przez ⌘Q i po instalacji w Aplikacjach uruchom raz poniższe polecenie.

```sh
clear
open "/Applications/Cloud Photos.app" --args --index-syncthing-pictures
```

Cloud Photos sprawdzi obecność `.stfolder`. Jeśli katalog zawiera już ten folder, jego podfolder albo folder nadrzędny, aplikacja pominie dodawanie. Inne lokalizacje możesz dodać ręcznie jako albumy.

Skanowanie pomija foldery o nazwach `Photos Library.photoslibrary`, `.stversions`, `.stfolder`, `.thumbnails` i `.Trash`. Jeżeli biblioteka Apple ma inną nazwę, dodaj ręcznie wybrane podfoldery ze zdjęciami.

> Indeksowanie pozostawia oryginały na miejscu. Usunięcia i przeniesienia plików mogą zostać zsynchronizowane z innymi urządzeniami. Zachowaj osobną kopię zapasową.

## Projekt

Kod rozwijamy na wspólnej gałęzi `main`. Kompilacja ze źródeł korzysta z ikony Lap. Wydanie ARM64 ma osobną ikonę. Samo zainstalowanie pakietu nie zmienia Docka ani domyślnej przeglądarki zdjęć.

[Licencja GPL-3.0-or-later](LICENSE) · [Komponenty zewnętrzne](THIRD_PARTY_NOTICES.txt) · [Oryginalny opis Lap](README-Lap.md)
