## 3.7.0 (02.01.2027)

### Nowe funkcje

- **Tylko Linux:** Dodano zaokrąglone rogi głównego okna (`8px`, w stylu Windows 11) przy aktywnych dekoracjach po stronie klienta, z automatycznym powrotem do ostrych rogów, gdy nie są obsługiwane
- **Tylko Linux:** Dodano obsługę pakowania Flatpak oraz metadane Flathub

### Poprawki błędów

- **Tylko Linux:** Naprawiono wykrywanie dołączonych zasobów Nexus Mods w pakietach `.AppImage`, `.deb`, `.rpm` i `.snap`
- **Tylko Linux:** Zablokowano zmianę rozmiaru i maksymalizację głównego okna, aby zachować docelowy stały rozmiar
- **Tylko Linux (Flatpak):** Naprawiono wybór folderu gry przez portal systemowy oraz wykrywanie instalacji Steam na hoście

## 3.6.0 (01.01.2027)

### Nowe funkcje

- **Tylko Linux:** Dodano formaty pakietów `.rpm` i `.snap` obok `.AppImage`, `.deb` oraz `.tar.gz`
- **Tylko Linux:** Dodano obsługę zmiennej `XDG_DATA_HOME` dla katalogu danych aplikacji
- **Tylko Linux:** Dodano ustawianie identyfikatora aplikacji Wayland oraz automatyczną rejestrację ikony pulpitu dla poprawnej integracji z paskiem zadań i menu aplikacji
- **Tylko Linux:** Dodano automatyczną aktualizację w aplikacji dla pakietów `.deb` i `.rpm` przez `pkexec` (z automatycznym fallbackiem do systemowego instalatora) oraz automatycznym ponownym uruchomieniem po aktualizacji

### Ulepszenia wydajności

- **Linux/macOS (Wine):** Zastąpiono kopiowanie katalogu danych aplikacji w Wine dowiązaniem symbolicznym przy każdym uruchomieniu, z minimalnym kopiowaniem awaryjnym dla środowisk w piaskownicy

### Poprawki błędów

- **Tylko Linux:** Ukryto zdublowany natywny pasek tytułu okna dzięki dekoracjom po stronie klienta oraz umożliwiono przeciąganie okna za górny pasek nawigacji
- **Tylko Linux:** Dołączono wymagane biblioteki współdzielone (m.in. `libxkbcommon-x11`) do pakietów `.AppImage` i `.snap` oraz zadeklarowano zależności uruchomieniowe w pakietach `.deb` i `.rpm`
- **Tylko Linux:** Zapobieżono wzajemnemu przysłanianiu się wpisów `.desktop` z `.AppImage` i `.deb` w menu systemu oraz poprawiono uprawnienia ikon
- **Tylko Linux:** Naprawiono auto-aktualizację `.AppImage`, aby pobierała artefakt `.AppImage` zamiast `.tar.gz`, oraz poprawiono uprawnienia plików w archiwach `.tar.gz`
- **Tylko Linux:** Naprawiono uruchamianie pakietów `.snap` na `core24` poprzez obsługę GPU/Vulkan (`mesa-2404`), dołączenie `libvulkan.so.1`, podpięcie socketu Wayland i czyszczenie nieosiągalnych ścieżek ICD Vulkana z hosta
- **Linux/macOS:** Dodano automatyczny fallback do zaszyfrowanego pliku `auth-session.enc`, gdy systemowy pęk kluczy jest niedostępny

## 3.5.0 (01.01.2027)

### Nowe funkcje

- Dodano automatyczne sprawdzanie aktualizacji wszystkich zainstalowanych modów przy włączonej opcji **Uruchom wszystkie mody** oraz aktualizowanie wszystkich nieaktualnych modów przed uruchomieniem gry
- Dodano argument `--show-splash` do parametrów uruchamiania gry (w tym do ręcznego polecenia uruchamiania w zakładce **Diagnostyka**)

### Poprawki błędów

- **Tylko Linux:** Włączono obsługę Wayland, X11 oraz font-kit w GPUI, naprawiając wyświetlanie okien i renderowanie czcionek na Linuksie
- **Tylko macOS:** Usunięto przestarzałą synchronizację ustawienia systemowego `AppleLanguages` przy zmianie języka aplikacji

## 3.4.0 (30.12.2026)

### Nowe funkcje

- Dodano płynne animacje interfejsu dla przejść między stronami, kart, okien modalnych, menu rozwijanych, powiadomień oraz stanów najechania
- Dodano automatyczne wykrywanie systemowych ustawień animacji/ruchu wraz z ręcznym przełącznikiem w zakładce **Ustawienia**

### Poprawki błędów

- **Tylko Windows:** Naprawiono niewyraźne renderowanie czcionek poprzez aktualizację do GPUI 0.3.0 z natywnym podpikselowym wygładzaniem ClearType

## 3.3.0 (29.12.2026)

### Nowe funkcje

- Dodano okresowe sprawdzanie aktualizacji w tle dla kanałów `stable` i `beta`, dzięki czemu otwarta aplikacja automatycznie wykrywa nowe wersje bez konieczności ponownego uruchamiania
- Wstrzymano wyświetlanie okna aktualizacji podczas gdy gra jest uruchomiona — okno pojawia się automatycznie po zamknięciu gry

## 3.2.0 (28.12.2026)

### Nowe funkcje

- Zastąpiono osobny ekran startowy aktualizacji zintegrowanym oknem aktualizacji wewnątrz aplikacji, wyświetlającym przetłumaczoną listę zmian i postęp pobierania na żywo
- **Tylko macOS:** Aktualizacje wyświetlają się i instalują teraz bezpośrednio w oknie aktualizacji wewnątrz aplikacji z wykorzystaniem Sparkle pod spodem, zastępując natywne okno Sparkle

### Poprawki błędów

- Naprawiono otwieranie się głównego okna w tle przy uruchamianiu aplikacji oraz po restarcie po aktualizacji

## 3.1.1 (28.12.2026)

### Nowe funkcje

- Dodano przycisk **Lista zmian** w zakładce **Ustawienia**, umożliwiający przeglądanie informacji o wydaniach bezpośrednio w aplikacji
- Dodano przetłumaczone informacje o wydaniach we wszystkich obsługiwanych językach aplikacji — w oknie **Lista zmian**, na ekranie aktualizacji oraz w aktualizacjach Sparkle na macOS
- **Tylko macOS:** Zsynchronizowano wybrany język aplikacji z systemem macOS, dzięki czemu natywne okna (np. Sparkle Updater) korzystają z wybranego języka

## 3.0.4 (28.12.2026)

- **Tylko macOS:** Automatycznie uruchamia Steam w tle podczas startowania gry przez NotProton, jeśli Steam nie jest jeszcze otwarty — nie trzeba go już włączać ręcznie
- **Tylko macOS:** Dodano powiadomienie podczas oczekiwania na uruchomienie Steam przed startem gry

## 3.0.3 (28.12.2026)

- Przeniesiono zakładkę **Biblioteka** na pierwszą pozycję w górnym pasku nawigacji dla szybszego dostępu do zainstalowanych modów
- Dopasowano kolejność modów w **Bibliotece** do kolejności katalogu w **Przeglądaj mody**
- Zaktualizowano przycisk powrotu na stronach modów, aby wracał do poprzedniego widoku (**Biblioteka** lub **Przeglądaj mody**)
- Naprawiono błąd, przez który domyślne tło aplikacji mogło znikać po aktualizacji, oraz poprawiono niezawodność pamięci podręcznej obrazów

## 3.0.0 (26.12.2026)

- Pełne przepisanie aplikacji w **Rust** — szybsze uruchamianie, mniejsze zużycie pamięci i płynniejszy, bardziej responsywny interfejs
- Bezproblemowe aktualizacje w miejscu bez wyskakujących instalatorów po przejściu na wersję 3.0.0
- Dodano nową zakładkę **Diagnostyka** z automatyczną diagnostyką, szybkim dostępem do folderów i raportami gotowymi do udostępnienia

## 2.3.9 (10.12.2026)

- Ogólne poprawki stabilności i naprawy błędów

## 2.3.8 (05.12.2026)

- Dodano opcję „Zaloguj się przez Discord” w menu konta do bezpośredniego logowania przez Discord
- Zaktualizowano ikony i etykiety w menu konta oraz dodano wyświetlanie nazwy użytkownika jako zapasowej, gdy nazwa wyświetlana na Discordzie nie jest ustawiona

## 2.3.7 (03.12.2026)

- Dodano obsługę nowej odznaki roli Moderatora i tagu gracza w pasku nawigacji, oknie profilu, tabeli rankingowej PvP oraz informacjach o graczu w grze
- Dodano wyświetlanie odznak ról i wskaźników awatarów w tabeli rankingowej PvP
- Ulepszono synchronizację konta i ról Discorda z aktualizacjami w czasie rzeczywistym po zmianie statusu na Discordzie

## 2.3.6 (03.12.2026)

- Dodano nową sekcję Ranking z widokami Tabela, Mecze i Statystyki, w tym wyszukiwaniem graczy, filtrowaniem i stronicowaniem
- Przeprojektowano okno zarządzania profilem z synchronizacją profilu Discord i ulepszonymi powiadomieniami
- Zaktualizowano nagłówki okien modalnych, przyciski zamykania oraz style interaktywne w całej aplikacji dla lepszej wygody użytkowania

## 2.3.5 (01.12.2026)

- Ulepszono nawigację kontrolerem i klawiaturą z płynniejszym przełączaniem między myszą a padem
- Dopracowano podświetlenia fokusu i obramowania kart na stronach Przeglądaj i Biblioteka dla czytelniejszego wyboru
- Zaktualizowano styl i układ interfejsu w menu, oknach modalnych i widokach zarządzania modami dla lepszej spójności i czytelności
- Ogólne poprawki stabilności i naprawy błędów

## 2.3.4 (30.11.2026)

- Dodano motywy wizualne i osobne ikony dla kanałów wydań Beta i Development
- Poprawiono kompatybilność i wykrywanie środowisk uruchomieniowych Wine oraz Proton
- Ogólne poprawki stabilności i naprawy błędów

## 2.3.3 (27.11.2026)

- Różne drobne poprawki błędów

## 2.3.2 (27.11.2026)

- Różne drobne poprawki błędów
