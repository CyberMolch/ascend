## Shared

off = Wył.
on = Wł.
decrease = Zmniejsz
increase = Zwiększ
reveal = Pokaż hasło
previous = Poprzedni
next = Następny
close = Zamknij
cancel = Anuluj
# A number's marks: between thousands, before decimals.
number-group = { " " }
number-decimal = ,

## Tray: Windows menu words

tray-open = Otwórz ASCEND
tray-stop = Zatrzymaj trainer
tray-overlay = Nakładka
tray-quit = Zakończ
# tray-hidden = ASCEND keeps running
# tray-hidden-body = It is in the notification area by the clock: its icon opens it again, its menu quits it. Settings > App can make the close button quit instead.

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = brak połączenia
failure-no-browser = nie zainstalowano Microsoft Edge WebView2 Runtime
failure-signed-out = wylogowano
failure-not-found = nie znaleziono
failure-unsupported = na razie brak obsługi
failure-setup-needed = wymagana konfiguracja (Ustawienia → Ogólne)
failure-game-not-found = nie znaleziono gry
failure-launch-failed = launcher nie mógł uruchomić gry: szczegóły w logu
failure-not-started = gra nie uruchomiła się na czas: sprawdź jej launcher i spróbuj ponownie
failure-not-running = gra nie została uruchomiona na czas: uruchom ją i spróbuj ponownie
failure-external-launch = ten trainer działa tylko z grą uruchomioną przez ciebie: uruchom ją, potem naciśnij Gra + trainer
failure-game-exited = gra została zamknięta, zanim trainer się do niej dostał
failure-refused = odrzucono
failure-elevated = gra działa jako administrator: uruchom ASCEND ponownie jako administrator
failure-protected = zabezpieczenia gry blokują trainery
failure-needs-64 = trainer wymaga 64-bitowej wersji gry: uruchom ją
failure-needs-32 = trainer wymaga 32-bitowej wersji gry: uruchom ją
failure-load-failed = nie udało się załadować trainera do gry: szczegóły w logu
failure-trainer-failed = trainer nie uruchomił się w grze: szczegóły w logu
failure-restart = gra jest już uruchomiona: zamknij ją, a potem uruchom stąd
failure-internal = coś poszło nie tak: szczegóły w logu
failure-place = { $why } (Ustawienia → Ogólne)

## Page

catalog-failed-tag = [ Brak katalogu ]
catalog-failed = Katalog gier niedostępny
catalog-failed-body = Nie udało się pobrać katalogu: { $why }. ASCEND spróbuje ponownie przy następnym uruchomieniu.
library-filter = filtruj gry
picker-filter = nazwa gry
# Optional selector: $count
page-search = { $count ->
    [one] szukaj · { $trainers } trainer
    [few] szukaj · { $trainers } trainery
    [many] szukaj · { $trainers } trainerów
   *[other] szukaj · { $trainers } trainera
}
page-search-none = szukaj trainerów
page-search-key = Ctrl K
page-add-game = Dodaj grę
page-get-on = Zdobądź na { $store }
page-add-manually = Dodaj grę ręcznie...
page-signed-out = Wylogowano
page-admin = Działa jako administrator: gry uruchomione jako administrator też się podłączą
page-overlay = Nakładka
page-star = Ulubione
page-folder = Otwórz folder gry
page-launcher = Otwórz w { $launcher }
page-source = Opcje gry
page-overlay-default = Nakładka: jak w ustawieniach
page-overlay-in-game = Nakładka: w grze
page-overlay-over = Nakładka: na wierzchu
page-overlay-off = Nakładka: wył.
page-custom = .exe
page-live = W grze
page-active = { $active }/{ $total } wł.
page-idle = Wył.
page-log = Log
page-binding = Naciśnij klawisze · Esc anuluj · Bksp przywróć
page-binding-unbind = Naciśnij klawisze · Esc anuluj · Bksp przywróć · Del usuń
page-hotkeys-on = Skróty wł.
page-hotkeys-off = Skróty wył.
disclaimer-title = Zanim zaczniesz
disclaimer-lead = ASCEND to nieoficjalna aplikacja dla twojego konta { $sources }, nietworzona ani niezatwierdzona przez { $sources }.
disclaimer-does = Co robi ASCEND
disclaimer-does-sign-in = Loguje się na twoje konto.
disclaimer-does-ask = Pobiera twoje gry, trainery i mapy z { $sources }.
disclaimer-does-download = Pobiera brakujące składniki tylko po naciśnięciu Pobierz.
disclaimer-does-local = Zapisuje logowanie i ustawienia na tym komputerze.
disclaimer-not = Czego ASCEND nie robi
disclaimer-not-password = Nie zapisuje hasła i nie wysyła go nigdzie poza { $sources }.
disclaimer-not-change = Nie zmienia twojego konta ani aplikacji { $sources }.
disclaimer-not-analytics = Nie zbiera statystyk ani nie wysyła o tobie żadnych danych twórcom.
disclaimer-risk = Trainery mogą skutkować banem w grach sieciowych. Używasz ich na własne ryzyko.
disclaimer-accept = Zgadzam się
disclaimer-exit = Wyjdź
signed-out-title = Błąd logowania
signed-out-body = Nie udało się zalogować do { $sources }. Przed ponowną próbą sprawdź połączenie z internetem i upewnij się, że aplikacja jest zainstalowana na tym komputerze i ma aktywną sesję. Bez logowania ASCEND nie może wczytać trainerów.
signed-out-no-browser = ASCEND łączy się z { $sources } przez Microsoft Edge WebView2 Runtime, którego nie ma na tym komputerze. Zainstaluj je i spróbuj ponownie. Bez tego trainery się nie wczytają.
signed-out-get-browser = Pobierz WebView2
signed-out-retry = Ponów próbę
signed-out-why = Powód: { $why }
signed-out-trying = Logowanie…
signed-out-close = Zamknij
signed-out-form-title = Zaloguj się
signed-out-unofficial = Nieoficjalne logowanie
signed-out-form-body = ASCEND nie jest tworzone przez { $sources }. Hasło trafia wyłącznie do { $sources } i nie jest zapisywane.
signed-out-login = E-mail lub nazwa użytkownika
signed-out-password = Hasło
signed-out-sign-in = Zaloguj się
signed-out-confirm = Potwierdź w małym oknie, że jesteś człowiekiem
signed-out-no-account = Nie masz konta?
signed-out-sign-up = Załóż konto
signed-out-reset = Nie pamiętasz hasła?
setup-title = Składniki
setup-title-missing = Brakujące
setup-body = ASCEND potrzebuje ich do logowania i uruchamiania trainerów.
setup-missing = Brak na tym komputerze
setup-download = Pobierz
setup-update = Zaktualizuj do { $version }
setup-cancel = Anuluj
setup-retry = Spróbuj ponownie
setup-why = Powód: { $why }
setup-installing = Instalowanie…
setup-progress = { $done } z { $total } MB
setup-progress-open = { $done } MB
setup-check = Sprawdź aktualizacje
setup-checking = Sprawdzanie…
setup-current = Wszystko jest aktualne
setup-open = Otwórz
page-minimize = Minimalizuj
page-maximize = Maksymalizuj
page-restore = Przywróć

## Control center

# nav-control = Control Center
# nav-library = Library
# nav-plugins = Plugins
# control-ready = System ready
# control-missing = Components missing
# control-waiting = Checking the system
# control-session = Start a session
# control-session-about = Start a game with its trainer: the mods, hotkeys and overlay you set for it.
# control-pick = Choose a game ...
# control-open-trainer = Open the trainer
# control-games = { $count ->
#     [one] { $count } game
#    *[other] { $count } games
# }
# control-collections = Collections & favorites
# control-collections-about = Save mod values as sets and star your games, in each game's trainer.
# control-favorites = { $count ->
#     [one] { $count } favorite
#    *[other] { $count } favorites
# }
# control-overlay = Overlay layout
# control-overlay-about = The overlay in the game: its mode, panels and keys.
# control-remote = Remote access
# control-remote-about = Control the trainer from your phone on the same network.
# control-active = Active
# control-hotkeys = Hotkeys
# control-hotkeys-about = Keys for the mods, everywhere or only in the running game.
# control-updates = Updates & release notes
# control-updates-about = Version { $version }: what changed, and whether a newer one is out.
# control-update-current = Up to date
# control-update-new = Update available
# control-update-none = No update channel
# control-update-failed = Check failed
# control-library = Game library
# control-library-about = Your installed games, with their trainers.
# control-all = All ({ $count })
# control-with-trainer = With trainer ({ $count })
# control-favorite-games = Favorites ({ $count })
# control-search = Search a game ...
# control-tiles = Tiles
# control-list = List
# control-tag-trainer = Trainer
# control-state-ready = Ready
# control-state-update = Trainer update pending
# control-state-unverified = Version not checked
# control-state-none = No trainer
# control-open = Open { $game }

## Library

library-favorites = Ulubione
library-games = Gry
library-no-match = Brak wyników
library-add = + Dodaj
library-add-game = Dodaj grę
library-resize = Zmień rozmiar listy gier
library-live = W grze
library-scanning-tag = [ Szukanie ]
library-scanning = Szukanie zainstalowanych gier
library-scanning-body = ASCEND sprawdza katalog gier i zainstalowane launchery.
library-empty-tag = [ Brak gier ]
library-empty = Nie znaleziono zainstalowanych gier
library-empty-body = ASCEND szuka w Steam, Epic, GOG, Ubisoft, Xbox, Rockstar i EA gier, do których ma trainery.
library-source-exe = EXE  { $file }
library-source-add = + Dodaj .exe
library-source-change = Zmień .exe
library-source-remove = Usuń .exe
library-source-trainer = Zmień trainer...
library-source-own-trainer = Własny trainer
library-source-version = Wersja
library-version-row = { $count ->
    [one] { $date } · { $count } mod
    [few] { $date } · { $count } mody
    [many] { $date } · { $count } modów
   *[other] { $date } · { $count } moda
}
library-version-latest = { $count ->
    [one] { $date } · { $count } mod · najnowsza
    [few] { $date } · { $count } mody · najnowsza
    [many] { $date } · { $count } modów · najnowsza
   *[other] { $date } · { $count } moda · najnowsza
}
library-version-loading = Ładowanie...
library-version-none = Brak wersji na liście

## Picker

picker-title = Dodaj grę
picker-owned = Pasuje kilka gier: która to?
picker-unowned = Nie rozpoznano gry. Szukaj w katalogu po nazwie.
picker-in-library = { $store }  W bibliotece
picker-prompt = Wybierz plik .exe gry
picker-trainer-title = Wybierz trainer
picker-trainer = Najpierw inne sklepy, potem wg nazwy: trainer do innej wersji może nie pasować
picker-in-use = W użyciu
picker-find-title = Znajdź grę
picker-find = Każdy trainer wg nazwy · ↑ ↓ aby wybrać, Enter aby otworzyć

## Cheats

cheats-failed-tag = [ Brak danych ]
cheats-failed = Nie pobrano listy modów
cheats-failed-body = Nie udało się pobrać listy modów: { $why }. ASCEND spróbuje ponownie przy kolejnym otwarciu gry.
cheats-filter = filtruj mody
cheats-pinned = Przypięte
cheats-kept = Pobrana lista modów zostaje na dysku.
cheats-notes = Przeczytaj przed grą
cheats-no-trainer-tag = [ Brak trainera ]
cheats-no-trainer = Brak trainera: { $game }
cheats-no-trainer-body = Do tej gry nie ma jeszcze trainera. Gdy się pojawi, ASCEND oznaczy grę w bibliotece.
cheats-other-store = Dla tego sklepu jeszcze go nie ma, ale wersja z { $store } ma trainer. Wersje mogą się różnić między sklepami, więc może nie pasować do twojej.
cheats-use-trainer = Użyj trainera z { $store }
cheats-other-trainer = Inny trainer...
cheats-not-installed = Niezainstalowana · dodaj grę, aby używać jej modów
cheats-loading-tag = [ Ładowanie ]
cheats-loading = Ładowanie listy modów
# Optional selector: $count
cheats-shown = { $count ->
    [one] { $shown } mod
    [few] { $shown } mody
    [many] { $shown } modów
   *[other] { $shown } moda
}
cheats-no-match = Brak wyników
cheats-updated = Nowa wersja gry
cheats-updated-body = Trainer nie obsługuje jeszcze tej wersji gry. Do czasu aktualizacji trainera mody mogą nie działać.
cheats-set = Ustaw
cheats-set-done = OK
cheats-execute = Wykonaj
cheats-execute-done = OK
cheats-save = Zapisz
# Optional selector: $count
cheats-saved = Zapisano { $saved }
cheats-save-tip = Mody aktywne pod koniec sesji włączą się ponownie na początku następnej.
cheats-reset = Reset
cheats-no-collections = Brak kolekcji
cheats-collect-tip = Do kolekcji trafią tylko włączone mody.
cheats-edit = Edytuj
cheats-delete = Usuń
cheats-name-field = nazwa
cheats-cancel = Anuluj
cheats-name = Nazwa
cheats-icon = Ikona
# Optional selector: $count
cheats-collection-mods = { $count ->
    [one] { $mods } mod
    [few] { $mods } mody
    [many] { $mods } modów
   *[other] { $mods } moda
}
cheats-edit-collection = Edytuj kolekcję
cheats-new-collection = Nowa kolekcja
cheats-pin = Przypnij
cheats-unpin = Odepnij

## Hotkeys

hotkeys-press-keys = Ustaw skrót
hotkeys-off = Wył.
hotkeys-in-game = W grze
hotkeys-global = Wszędzie
hotkeys-enabled = Skróty
hotkeys-enabled-hint = skróty klawiszowe trainera w trakcie sesji
hotkeys-works-in = Gdzie działają
hotkeys-works-in-hint = „W grze” oznacza, że skróty działają tylko w aktywnym oknie gry
hotkeys-bind-hint = Esc anuluj · Bksp przywróć · Del usuń
hotkeys-clash = { $keys } jest już przypisany do: { $name }
hotkeys-clash-overlay = { $keys } jest zarezerwowany dla nakładki
hotkeys-keep = Zostaw oba
hotkeys-rebind = Przypisz ponownie
hotkeys-shared-tip = inny mod ma ten sam skrót: zadziałają oba

## Trainer

trainer-none = Brak trainera
trainer-mods = { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
}
trainer-from = Trainer { $store }
trainer-version = v{ $version }
trainer-version-unknown = Nieznana wersja
trainer-not-installed = Niezainstalowana
trainer-update-pending = Do aktualizacji
trainer-sessions = { $count ->
    [one] { $count } sesja
    [few] { $count } sesje
    [many] { $count } sesji
   *[other] { $count } sesji
}
trainer-played-min = { $count } min gry
# Optional selector: $count
trainer-played-hours = { $hours } h gry

## Run

run-no-cheats = nie wczytano listy modów
run-preparing = Przygotowanie trainera
run-launching = Uruchamianie gry
run-waiting = Czekanie na grę
run-attaching = Ładowanie trainera
run-stopping = Zatrzymywanie trainera
run-stop = Stop
run-launch = Gra + trainer
run-enter = Enter
run-session = Sesja
run-last-session = Ostatnia sesja
run-active = Aktywne
run-hotkeys = Skróty
run-idle = Trainer wył. · mody dostępne po starcie
run-unconfirmed-title = Nowa wersja gry
run-unconfirmed-body = Trainer nie obsługuje jeszcze tej wersji gry. Do czasu aktualizacji trainera mody mogą nie działać. Uruchomić mimo to?
run-unconfirmed-skip = Zawsze uruchamiaj
run-ask-cancel = Anuluj
run-unconfirmed-play = Uruchom mimo to
run-unconfirmed-ask = Pytaj po aktualizacji gry
run-unconfirmed-ask-hint = pytaj przed uruchomieniem, gdy wersja gry jest nowsza niż obsługiwana przez trainer
run-outside-title = Uruchom grę sam
run-outside-body = Ten trainer łączy się tylko z grą uruchomioną poza ASCEND, a gra nie jest uruchomiona. Uruchom ją, poczekaj, aż się wczyta, potem naciśnij Gra + trainer.
run-outside-start = Uruchom grę
run-elevate-title = Gra działa jako administrator
run-elevate-body = ASCEND też musi działać jako administrator, żeby się do niej podłączyć, razem ze skrótami i nakładką.
run-elevate-restart = Uruchom ponownie jako administrator
run-rival-wait = Czekanie na zamknięcie { $app }
run-rival-close = Zamknij { $app }
run-rival-elevated = { $app } działa jako administrator: zamknij ręcznie, a potem uruchom ponownie

## Map

teleport-failed = Błąd teleportu: { $why }
map-failed-tag = [ Brak mapy ]
map-failed = Mapa niedostępna
map-failed-body = Nie udało się jej wczytać: { $why }.
map-title = Mapa
map-none = Brak interaktywnej mapy tej gry
map-link = Powiąż mapę
map-unlink = Odłącz mapę
map-link-title = Powiąż mapę
map-link-caption = Który tytuł pasuje do tej gry?
map-link-empty = Nie znaleziono gry o tej nazwie w katalogach map.
map-refresh = Odśwież
map-tour = Przewodnik po mapie
map-data = Dane
map-import-from = Importuj z { $source }
map-loading-tag = [ Ładowanie ]
map-loading = Ładowanie mapy
map-loading-body = Po pierwszym wczytaniu pinezki i kafelki mapy zostają na dysku.
map-search = szukaj miejsca, grupy lub słowa
map-search-in = szukaj tutaj
map-search-key = Ctrl F
map-search-clear = Wyczyść wyszukiwanie
map-unfinished = Mapa wciąż powstaje. Niektórych pinezek może brakować, a ich położenie może się zmienić.
map-view = Widok
map-view-everything = Wszystko
map-view-nothing = Nic
map-view-custom = Własny
map-view-count = { $view } ({ $count })
map-my-views = Moje widoki
map-view-save-current = Zapisz bieżący jako widok…
map-view-rename = Zmień nazwę
map-view-delete = Usuń
map-view-changed = Zmieniono ten widok
map-view-reset = Resetuj
map-view-update = Zaktualizuj
map-view-save-new = Zapisz jako nowy…
map-view-show-only = Pokaż tylko to
map-view-show-all = Pokaż wszystko
map-view-save = Zapisz widok
map-view-rename-title = Zmień nazwę widoku
map-view-name = Nazwa
map-view-cancel = Anuluj
map-view-keeps = Co zapisuje
map-view-groups = Grupy na mapie
map-view-found = Filtr znalezionych
map-view-all = Wszystkie
map-view-none = Brak
map-view-some = { $names } ({ $shown } z { $all })
map-view-kept = Zapisywane osobno dla każdej mapy, na tym komputerze.
map-found = Znaleziona
map-found-count = Znalezione
map-found-in = Znalezione · { $group }
map-found-percent = · { $percent }%
map-mark-found = Oznacz jako znalezioną
map-mark-all-found = Oznacz wszystkie jako znalezione
map-clear-found = Wyczyść znalezione
map-unfound = Nieznalezione
map-back = Wróć do wszystkich grup
map-on-map = Na mapie
map-teleport = Teleportuj
map-teleportable-only = Tylko z teleportem
map-teleport-here = Teleportuj tutaj
map-teleport-height = Wysokość teleportu
map-teleport-height-hint = Dodawana do wysokości teleportu do pinezek i punktów mapy, w jednostkach gry
map-pin-here = Przypnij tutaj
map-pin-shot = Przypnij ze zrzutem
map-confirm-teleport = Potwierdź teleport
map-delete-pin = Usuń pinezkę
map-delete-pin-hint = Usuwa ją z Moich pinezek
map-confirm-delete = Potwierdź usunięcie
map-confirm-delete-hint = Naciśnij ponownie, aby usunąć na stałe
map-add-pin = Dodaj moją pinezkę tutaj
map-my-pin = Moja pinezka
map-my-pins = Moje pinezki
# Optional selector: $count
map-pin-name = Moja pinezka { $number }
map-name-field = nazwij pinezkę
map-note-field = notatka
map-no-pins = Aby dodać pinezkę, kliknij mapę prawym przyciskiem myszy.
map-group = Grupa
map-group-none = Brak grupy
map-group-pick = Wybierz grupę
map-group-search = Szukaj grupy
map-built-in = Wbudowane
map-my-map = Moja mapa
map-mine = Moja
map-group-new-in = Nowa grupa w: { $category }…
map-category-new = Nowa kategoria…
map-group-new = Nowa grupa
map-group-name = Nazwa
map-group-category = Kategoria
map-category-name = Nazwa nowej kategorii
map-group-color = Kolor
map-group-color-follows = Kolor kategorii
map-group-cancel = Anuluj
map-group-save = Zapisz grupę
map-icon = Ikona
map-icon-pick = Wybierz ikonę
map-icon-search = Szukaj ikony
map-icon-default = Domyślna
map-icon-upload = Prześlij…
map-my-icons = Moje ikony
map-my-icon = Moja ikona
map-regions = Regiony
map-layer-regions = Regiony
# Optional selector: $count
map-places = { $count ->
    [one] { $places } miejsce
    [few] { $places } miejsca
    [many] { $places } miejsc
   *[other] { $places } miejsca
}
map-no-matches = Brak wyników. Spróbuj wpisać nazwę grupy lub krótsze słowo.
map-show-more = Pokaż jeszcze { $count }
map-nearby = W pobliżu
map-copy = Kopiuj
map-copied = Skopiowano
map-hide-group = Ukryj całą grupę { $group } na mapie
map-hide-group-hint = Przywrócisz ją opcją „Na mapie” na jej liście
map-this-pin = Ta pinezka
map-pin-hide = Ukryj tę pinezkę
map-pin-hide-hint = Znika z mapy i z liczników
map-pin-unhide = Pokaż tę pinezkę
map-pin-unhide-hint = Wraca na mapę i do liczników
map-pin-copy = Utwórz własną kopię
map-pin-copy-hint = Ukrywa oryginał i dodaje twoją kopię do tej grupy
map-add-media = Dodaj media
map-media-remove = Usuń
map-hidden-pins = Ukryte pinezki
map-pin-drag = Alt + przeciągnij, by przenieść
map-video = Wideo
map-photo = Zdjęcie
map-layer-labels = Nazwy miejsc
map-layer-clusters = Łącz sąsiednie pinezki
map-layer-mini-clusters = Także na minimapie
map-layer-rises = Wysokości w pobliżu
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Otwórz mapę
map-sidebar = Przełącz pasek boczny
map-media = Media
map-follow = Śledź gracza
map-zoom-in = Przybliż
map-zoom-out = Oddal
map-layers = Warstwy
map-style = Styl mapy
map-show-on-map = Pokaż na mapie
map-more = Więcej
map-keys-game = W aktywnym oknie gry
map-pin-off = Uruchom grę, żeby przypiąć swoją pozycję
map-follow-off = Uruchom grę, żeby śledzić
map-teleport-off = Uruchom grę, żeby teleportować
map-this-spot = To miejsce
map-pin-name-new = Moja pinezka { $number }
map-teleported = Teleportowano
map-pin-deleted = Usunięto pinezkę
map-imported = Zaimportowano
map-import-counts = Znalezione: { $found } · nowe pinezki: { $added } · zaktualizowane: { $updated }
map-import-failed = Nie zaimportowano: { $why }
map-pack-export = Eksportuj paczkę…
map-pack-import = Importuj paczkę…
map-pack-export-title = Eksportuj paczkę
map-pack-import-title = Importuj paczkę
map-pack-name = Nazwa
map-pack-author = Autor
map-pack-description = Opis
map-pack-holds = Co zawiera
map-pack-counts = Pinezki: { $pins } · grupy: { $groups } · kategorie: { $categories } · ukryte: { $hidden }
map-pack-size = Rozmiar ok. { $size }
map-pack-with-progress = Z moim postępem
map-pack-with-views = Z moimi widokami ({ $count })
map-pack-views = Widoki: { $count }
map-pack-take-progress = Z postępem z paczki (tylko dodaje znalezione)
map-pack-save = Eksportuj…
map-pack-take = Importuj
map-pack-restore = Przywróć
map-pack-cancel = Anuluj
map-pack-pick = Wybierz paczkę
map-pack-file = Paczka mapy
map-pack-saved = Wyeksportowano paczkę
map-pack-not-saved = Nie wyeksportowano: { $why }
map-pack-taken = Zaimportowano paczkę
map-pack-restored = Przywrócono Moją mapę
map-pack-unreadable = To nie jest paczka albo plik jest uszkodzony
map-pack-by = Autor: { $author } · wersja { $revision }
map-pack-revision = Wersja { $revision }
map-pack-elsewhere = Ta paczka jest do mapy { $map }: otwórz tamtą mapę, żeby ją zaimportować.
map-pack-own = Twoja własna mapa: Moja mapa wróci do tej wersji.
map-pack-newer = Aktualizuje paczkę, którą już masz (wersja { $revision }).
map-pack-older = Starsza niż ta, którą już masz (wersja { $revision }).
map-pack-same = Masz już tę wersję.
map-pack-remove = Usuń paczkę
map-pack-remove-again = Naciśnij ponownie, aby usunąć
map-pack-not-removed = Nie usunięto: { $why }
map-pack-pin-copy-hint = Możesz ją edytować; ta zostaje w swojej paczce
map-pin-show-anyway = Pokaż mimo to
map-pin-show-anyway-hint = Wraca na mapę, mimo że paczka ją ukrywa
map-pin-hidden-by = Ukryta przez: { $who }
map-hidden-by-you = ciebie
map-actions = Akcje
map-group-new-here = Nowa grupa tutaj…
map-show-all = Pokaż wszystkie
map-hide-all = Ukryj wszystkie
map-group-show = Pokaż na mapie
map-group-hide = Ukryj na mapie
map-mark-unfound = Oznacz jako nieznalezioną
map-group-edit = Edytuj grupę…
map-group-edit-title = Edytuj grupę
map-group-delete = Usuń grupę…
map-group-delete-title = Usuń grupę
map-group-delete-ask = Usunąć grupę { $name }? Jej pinezki zostaną w Moich pinezkach.
map-category-edit = Edytuj kategorię…
map-category-new-title = Nowa kategoria
map-category-edit-title = Edytuj kategorię
map-category-save = Zapisz kategorię
map-category-delete = Usuń kategorię…
map-category-delete-title = Usuń kategorię
map-category-delete-ask = Usunąć kategorię { $name } i jej grupy? Ich pinezki zostaną w Moich pinezkach.
map-pin-delete = Usuń pinezkę…
map-pin-delete-ask = Usunąć pinezkę { $name } na stałe?
map-delete = Usuń
map-pack-turn-on = Włącz
map-pack-turn-off = Wyłącz
map-pack-remove-menu = Usuń paczkę…
map-pack-remove-ask = Usunąć paczkę { $name }? Twoje oznaczenia znalezionych pinezek zostaną.
map-pack-remove-yes = Usuń
map-fold-all = Zwiń wszystko
map-unfold-all = Rozwiń wszystko
map-new = Nowe
map-list-which = Które pinezki
map-list-all = Wszystkie
map-list-from-packs = Z paczek
map-pack-details = Szczegóły…
map-pack-compare = Porównaj na mapie
map-compare-original = Oryginał
map-compare-with-packs = Z paczkami
map-pack-changes = Co zmienia ta paczka
map-pack-added = Dodane
map-pack-hidden = Ukryte
map-pack-replaced = Zastąpione kopiami z paczki
map-pack-files = Pliki
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] 1 grupa
    [few] { $groups } grupy
    [many] { $groups } grup
   *[other] { $groups } grupy
} · { $pins ->
    [one] 1 pinezka
    [few] { $pins } pinezki
    [many] { $pins } pinezek
   *[other] { $pins } pinezki
}
map-pack-pins = { $count ->
    [one] 1 pinezka
    [few] { $count } pinezki
    [many] { $count } pinezek
   *[other] { $count } pinezki
}
map-pack-files-count = { $icons ->
    [one] 1 ikona
    [few] { $icons } ikony
    [many] { $icons } ikon
   *[other] { $icons } ikony
} · { $media ->
    [one] 1 plik multimedialny
    [few] { $media } pliki multimedialne
    [many] { $media } plików multimedialnych
   *[other] { $media } pliku multimedialnego
}
map-with-key = { $name } ({ $key })
map-keys-map = Na mapie
map-find = Szukaj
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Przełącz media
map-media-turn-key = Shift ← →

## Overlay

overlay-dock-mods = Mody
overlay-dock-map = Mapa
overlay-dock-session = Sesja
overlay-dock-minimap = Minimapa
overlay-minimap-tag = [ Minimapa ]
overlay-no-live-map = Brak pozycji
overlay-no-live-map-hint = Minimapa śledzi pozycję gracza w grach z mapą, jeśli uruchomiony trainer potrafi odczytać tę pozycję.
overlay-mode = Tryb
overlay-mode-hint = w grze nakładka jest rysowana w obrazie gry, jeśli gra na to pozwala, a gra zachowuje fokus
overlay-mode-over = Na wierzchu
overlay-mode-in-game = W grze
overlay-unavailable = Nakładka w grze niedostępna
overlay-unavailable-body = Wygląda na to, że nakładka w grze nie działa dla tej gry pod Proton. Użyj zamiast tego panelu zdalnego: na telefonie albo w przeglądarce nakładki Steam (Shift+Tab).
overlay-unavailable-off = Wyłącz nakładkę dla tej gry
overlay-unavailable-ok = OK
overlay-hotkey = Skrót
overlay-hotkey-hint = połączenie klawiszy takich jak Ctrl, Shift lub Alt z jednym innym klawiszem, nieużywane przez inne aplikacje ani mody; skrót jest zajęty tylko w aktywnym oknie gry
overlay-minimap-hotkey = Skrót minimapy
overlay-minimap-hotkey-hint = pokazuje lub ukrywa minimapę; skrót jest zajęty tylko w aktywnym oknie gry
overlay-zoom-in-hotkey = Przybliż minimapę
overlay-zoom-in-hotkey-hint = przybliża minimapę; skrót jest zajęty tylko w aktywnym oknie gry
overlay-zoom-out-hotkey = Oddal minimapę
overlay-zoom-out-hotkey-hint = oddala minimapę; skrót jest zajęty tylko w aktywnym oknie gry
overlay-settings = Ustawienia nakładki
overlay-exclusive-title = Wyłączny pełny ekran
overlay-exclusive-body = W trybie wyłącznego pełnego ekranu nakładka może się nie pojawić, a gra może się zminimalizować. Nakładka działa najlepiej w trybie okna bez ramek. Można go włączyć w ustawieniach obrazu w grze.
overlay-exclusive-chip = Wyłączny pełny ekran: wybierz okno bez ramek
overlay-exclusive-skip = Nie pokazuj więcej
overlay-exclusive-ok = OK
overlay-exclusive-ask-hint = pytaj, gdy nakładka otwiera się nad grą w trybie wyłącznego pełnego ekranu

## Settings

settings = Ustawienia
settings-appearance = Wygląd
settings-overlay = Nakładka
settings-hotkeys = Skróty
settings-app = Ogólne
settings-resources = Zasoby
settings-plugins = Wtyczki
settings-about = Info
accent = Akcent
accent-hint = kolor oznaczeń aktywnej sesji
sidebar = Pasek boczny
sidebar-hint = co wyświetlać obok nazwy gry
sidebar-number = Numer
sidebar-thumbnail = Miniatura
panels = Panele
panels-hint = mapa i sesja nad modami lub obok nich
panels-top = Góra
panels-side = Bok
banner = Baner gry
banner-hint = Grafika gry za jej tytułem
language = Język
language-hint = język interfejsu ASCEND
language-system = Systemowy
language-option = { $name } ({ $percent }%)
language-override = Nadpisano
language-folder = Otwórz folder
language-folder-tip = Otwórz folder locales z plikami tłumaczeń
language-export = Eksportuj
language-export-tip = Zapisz plik tego języka, żeby przetłumaczyć brakujące teksty bez nadpisywania
language-reload = Przeładuj
language-reload-tip = Przeładuj pliki tłumaczeń z dysku
close-to-tray = Do zasobnika
close-to-tray-hint = zamknięcie okna nie wyłącza ASCEND; opcja „Zakończ” jest w menu ikony obok zegara
hide-from-capture = Ukryj w nagraniach
hide-from-capture-hint = okna ASCEND nie widać na zrzutach ekranu, nagraniach ani streamach
hide-from-capture-inside = nakładka w grze jest częścią obrazu gry: ukryte jest tylko okno ASCEND, a nie to, co rysuje w grze
folder-path = ścieżka folderu
folder-select = Wybierz folder
folder-choices = Znalezione foldery
settings-sounds = Dźwięki
sounds-toggle-on = Włączenie
sounds-toggle-on-hint = dźwięk o rosnącej wysokości po włączeniu moda
sounds-toggle-off = Wyłączenie
sounds-toggle-off-hint = dźwięk o opadającej wysokości po wyłączeniu moda
sounds-slider = Suwaki
sounds-slider-hint = krótki klik przy każdym kroku suwaka, także podczas przeciągania
sounds-number = Liczby
sounds-number-hint = krótki klik przy zmianie wartości
sounds-button = Przyciski
sounds-button-hint = klik po użyciu moda uruchamianego przyciskiem
sounds-selection = Wybór
sounds-selection-hint = dźwięk po wybraniu innej opcji
sounds-listen = Odsłuchaj
sounds-choose = Ustaw własny dźwięk z pliku WAV
sounds-reset = Przywróć domyślny dźwięk
sounds-refused = to nie jest plik WAV albo jest większy niż 1 MB
sounds-prompt = Wybierz plik WAV

## Look

look-preset = Szablony
look-preset-hint = Wczytaj lub zapisz wygląd
look-preset-default = Domyślny
look-preset-web = Web
look-name = Nazwa
look-save = Zapisz
look-rename = Zmień nazwę
look-delete = Usuń
look-refused-name = Podaj nazwę
look-refused-full = Za dużo zapisanych wyglądów: usuń jeden
look-refused-big = Za duży, żeby zapisać
look-accent-auto = Auto
look-mode = Tryb
look-mode-hint = Ciemny lub jasny
look-mode-dark = Ciemny
look-mode-light = Jasny
look-style = Styl
look-style-hint = Miękki albo wersaliki i ramki w stylu HUD
look-style-soft = Miękki
look-style-hud = HUD
look-surface = Powierzchnia
look-surface-hint = Jak panele układają się na stronie
look-surface-flat = Płaska
look-surface-subtle = Subtelna
look-surface-glass = Szklana
look-stage = Tło
look-stage-hint = Co znajduje się pod wszystkim
look-stage-plain = Jednolite
look-stage-clean = Czyste
look-stage-noisy = Ziarniste
look-stage-grid = Siatka
look-stage-image = Obraz
look-stage-video = Wideo
look-media = Plik
look-media-none = Brak pliku
look-media-choose = Wybierz plik
look-blur = Rozmycie
look-blur-hint = Na obrazie, w px
look-fps = Maks. fps
look-fps-hint = Klatki na sekundę rysowanego wideo
look-dim = Przyciemnienie
look-dim-hint = Ile koloru strony je przykrywa
look-density = Gęstość
look-density-hint = Ile miejsca zajmują kontrolki
look-density-compact = Kompaktowa
look-density-comfortable = Wygodna
look-density-spacious = Przestronna
look-motion = Ruch
look-motion-hint = Jak dużo elementów interfejsu się porusza
look-motion-none = Brak
look-motion-reduced = Ograniczony
look-motion-full = Pełny
look-theme = Motyw
look-layout = Układ
look-color = Kolor
look-details = Szczegóły
look-advanced = Zaawansowane
look-lightness = Jasność akcentu
look-lightness-hint = Jak jasny jest wybrany kolor
look-chroma = Nasycenie akcentu
look-chroma-hint = Jak żywy jest kolor
look-hue = Odcień akcentu
look-hue-hint = Położenie na kole barw
look-contrast = Kontrast
look-contrast-hint = Jak wyraźnie odcinają się tekst i obramowania
look-ground = Podkład
look-ground-hint = Jasność tła strony
look-lift = Uniesienie
look-lift-hint = Jak mocno panele odróżniają się od strony
look-pop-lift = Uniesienie okienek
look-pop-lift-hint = To samo dla menu i okien dialogowych
look-tint = Zabarwienie
look-tint-hint = Domieszka odcienia akcentu w szarościach
look-veil = Krycie
look-veil-hint = Własny kolor panelu nad tym, co pod spodem
look-frost = Matowienie
look-frost-hint = Rozmycie pod panelem, w px
look-pop-veil = Krycie okienek
look-pop-veil-hint = To samo dla menu i okien dialogowych
look-pop-frost = Matowienie okienek
look-pop-frost-hint = Oraz ich rozmycie
look-lens = Soczewka
look-lens-hint = Jak mocno krawędź załamuje obraz pod spodem
look-radius = Zaokrąglenie
look-radius-hint = Promień zaokrąglenia rogów, w px
look-text = Rozmiar tekstu
look-text-hint = Tekst główny, w px
look-nose = Wskaźnik
look-nose-hint = Okienko wskazuje swój cel
look-font = Czcionka interfejsu
look-mono = Czcionka mono
look-font-default = Domyślna
look-font-list = Zainstalowane czcionki
look-colors = Kolory
look-colors-hint = #RRGGBB, puste wylicza automatycznie
look-color-page = Strona
look-color-text = Tekst
look-color-success = Sukces
look-color-warning = Ostrzeżenie
look-color-danger = Błąd
look-color-info = Info
look-color-unset = Wyliczany
look-file = Plik motywu
look-file-hint = Wygląd jako JSON
look-copy = Kopiuj JSON
look-paste = Wklej JSON
look-reset = Resetuj

## Remote

remote = Panel zdalny
remote-open = Panel zdalny: sterowanie ASCEND z telefonu
remote-switch = Dostęp z telefonu
remote-hint = sterowanie ASCEND z telefonu w tej samej sieci
remote-address = Adres
remote-address-hint = wystarczy zeskanować kod aparatem telefonu; kod jest jednorazowy i zmienia się co pięć minut
remote-failed = brak adresu sieciowego dla panelu
remote-devices = Urządzenia
remote-devices-hint = sparowane telefony i przeglądarki; po cofnięciu dostępu urządzenie od razu się rozłącza
remote-no-devices = brak sparowanych urządzeń
remote-device = urządzenie { $number }
remote-unknown-device = Przeglądarka
remote-revoke = Cofnij
remote-trust = Panel działa przez nieszyfrowane HTTP. Każdy w tej sieci może podejrzeć przesyłane dane, dlatego z panelu należy korzystać tylko w zaufanej sieci.
remote-blocked = Zapora Windows blokuje telefony
remote-blocked-body = Zezwól ASCEND w sieciach prywatnych: Windows poprosi o uprawnienia administratora.
remote-allow = Zezwól w zaporze
remote-allowing = Czekanie na Windows
remote-allow-failed = Nie dodano reguły zapory: szczegóły w logu.
remote-public = Ta sieć jest publiczna
remote-public-body = Windows blokuje telefony w sieci publicznej: zmień ją na prywatną, jeśli jej ufasz.
remote-network-settings = Ustawienia sieci
remote-tips = Gdy telefon się nie łączy
remote-tip-network = Telefon i komputer muszą być w tej samej sieci. Połączenie nie zadziała przez dane komórkowe, sieć Wi-Fi dla gości ani VPN.
remote-tip-firewall = Zapora Windows może zablokować ASCEND bez ostrzeżenia, zwłaszcza w sieci publicznej. Zmień profil sieci na prywatny albo dodaj ASCEND do wyjątków: Zabezpieczenia Windows → Zapora i ochrona sieci → Zezwalaj aplikacji na dostęp przez zaporę.
remote-tip-isolation = Niektóre routery blokują połączenia między urządzeniami Wi-Fi (izolacja AP lub klientów). Wyłącz tę opcję albo użyj innej sieci.
remote-note-changed = Lista się zmieniła. Spróbuj ponownie.
remote-note-not-live = Najpierw uruchom grę.
remote-note-busy = Trwa inna sesja albo trainer jeszcze nie działa.
remote-note-nothing-on = Najpierw włącz co najmniej jeden mod.
remote-note-name = Najpierw nazwij kolekcję.
remote-note-full = Za dużo kolekcji dla tego trainera.

## Plugins

plugins-install = Instaluj
plugins-install-hint = folder lub archiwum .zip z plikiem manifest.json; przed instalacją trzeba zatwierdzić listę dozwolonych adresów
plugins-folder = Folder
plugins-zip = ZIP
plugins-pick-folder = Wybierz folder wtyczki
plugins-pick-zip = Wybierz .zip wtyczki
plugins-none = brak zainstalowanych wtyczek
plugins-approve-title = Zainstalować { $name } { $version }?
plugins-replaces = zastępuje wersję { $version }
plugins-hosts = Pobiera z
plugins-links = Otwiera linki do
plugins-no-hosts = brak
plugins-new = Nowy
plugins-sandbox = Wtyczka działa w izolacji i ma dostęp tylko do wymienionych adresów. Warto instalować wyłącznie zaufane wtyczki.
plugins-approve = Zatwierdź
plugins-cancel = Anuluj
plugins-version = wersja { $version }, zajmuje { $size }
plugins-remove = Usuń
plugins-value = wartość

## Resources

media-pictures = Obrazy
media-pictures-hint = grafiki gier i zdjęcia przypisane do pinezek
media-tiles = Kafelki map
media-tiles-hint = podkłady wczytanych map
media-videos = Wideo
media-videos-hint = nagrania przypisane do pinezek
resources-reading = Sprawdzanie rozmiaru…
resources-in-use = Zajęte miejsce
resources-in-use-hint = wszystkie dane zapisane przez ASCEND na tym komputerze
resources-clear = Wyczyść
resources-on-restart = Po restarcie
resources-clears-on-restart = Do usunięcia po restarcie
resources-clear-caches = Wyczyść cache
resources-clear-caches-hint = dane z sekcji poniżej nie zostaną usunięte
resources-clear-all = Wyczyść wszystko
resources-limit = Limit mediów
resources-limit-hint = po przekroczeniu limitu najpierw znikają pliki, których najdłużej nie używano
resources-limit-500m = 500 MB
resources-limit-1g = 1 GB
resources-limit-2g = 2 GB
resources-limit-5g = 5 GB
resources-limit-none = Brak
resources-kept = Bez zmian
resources-progress = Postęp na mapach
resources-progress-hint = znalezione i własne pinezki
resources-hotkeys = Skróty
resources-hotkeys-hint = przypisane skróty klawiszowe
resources-logs = Logi
resources-logs-hint = do dwóch plików; ich zawartość widać w panelu „Log”
resources-bytes = { $size } B
resources-kilobytes = { $size } KB
resources-megabytes = { $size } MB
resources-gigabytes = { $size } GB

## Log

log-title = Log
log-error = Błąd
log-warn = Uwaga
log-info = Info
log-debug = Debug
log-filter = filtruj log
log-follow = Śledź
log-copy-all = Kopiuj wszystko
log-copy = Kopiuj { $count }
log-copied = Skopiowano
log-clear = Wyczyść
log-folder = Folder
log-detail-empty = Kliknij wpis, aby zobaczyć i zaznaczyć całą treść

## About

about-version = Wersja { $version }
# about-tagline = Based on Impulse · free and open source (GPL-3.0)
# about-intro = ASCEND – Game Control Suite is a new interface for Impulse, the free and open-source trainer client by kitbyte. Every feature is Impulse's own: ASCEND adds none and keeps its GPL-3.0 license.
# about-github = Impulse on GitHub
# about-github-hint = the open-source project ASCEND is built on: its code, its license and its history
about-star = Gwiazdka
about-discord = Discord
# about-discord-hint = the Impulse community: questions, game and feature requests, chat
about-join = Dołącz
about-bug = Znaleziono błąd?
about-bug-hint = otwórz zgłoszenie i opisz, co się stało i co miało się stać; pomaga Log z paska stanu
about-report = Zgłoś
# about-support = Support the Impulse author
# about-support-hint = Impulse is free and open source; a coffee funds its next update
about-coffee = Postaw kawę
# about-contact = Contact the Impulse author
# about-contact-hint = for Impulse itself, or something private: { $address }
about-email = E-mail
alpha = Alpha
plugins-alpha-hint = wtyczki są eksperymentalne; format może się zmienić, a wtyczka może przestać działać po aktualizacji
remote-copy = kopiuj adres

## Updates

update-title = Aktualizacje
update-state-idle = wersja { $version }
# update-state-no-feed = version { $version } · no update channel is set up for this build
update-state-current = masz najnowszą wersję, { $version }
update-state-skipped = wersja { $version } jest pominięta: Sprawdź pokaże ją ponownie
update-state-checking = sprawdzanie aktualizacji...
update-state-available = dostępna jest wersja { $version }
update-state-downloading = pobieranie wersji { $version }...
update-state-ready = wersja { $version } jest gotowa: uruchom ASCEND ponownie, aby ją zainstalować
update-check-failed = nie udało się połączyć z listą wydań
update-install-failed = nie udało się zainstalować aktualizacji
update-check = Sprawdź
update-changelog = Zmiany
update-channel = Kanał aktualizacji
update-channel-hint = wersje wstępne pojawiają się wcześniej i bywają niestabilne; powrót do stabilnych nigdy nie cofa wersji
update-channel-stable = Stabilny
update-channel-pre = Wstępny
update-auto = Sprawdzaj aktualizacje
update-auto-hint = przy starcie i co kilka godzin; pobierana jest tylko lista wydań, nic o tobie nie jest wysyłane
update-title-available = Dostępna aktualizacja
update-title-new = Co nowego w { $version }
update-from-to = z { $current } na { $latest }
update-later = Później
update-skip = Pomiń tę wersję
update-restart = Uruchom ponownie
update-close = Zamknij
update-busy = trainer jest uruchomiony: aktualizacja zainstaluje się po zamknięciu ASCEND
update-no-notes = brak opisu wydania
update-chip-available = Aktualizacja { $version }
update-chip-downloading = Pobieranie...
update-chip-ready = Uruchom ponownie
update-changelog-hint = co zmieniło się w każdej wersji
update-open = Otwórz

## Help

help = Pomoc
help-filter = szukaj w pomocy
help-tour = Przewodnik
help-start = Start
help-no-match = Brak wyników: zapytaj na Discordzie
tour-next = Dalej
tour-done = Gotowe
tour-back = Wstecz
tour-skip = Pomiń krok
tour-exit = Zakończ przewodnik
tour-missing = Tego elementu nie ma teraz na ekranie: pomiń krok lub zakończ przewodnik.
tour-onboarding-title = Pierwsze kroki
tour-onboarding-keywords = start początek podstawy przegląd gdzie przewodnik powitanie
tour-onboarding-search = Tutaj znajdziesz dowolną grę z trainerem albo wciśnij Ctrl K w dowolnym miejscu.
tour-onboarding-add = Brakuje gry na liście? Dodaj ją tutaj, wskazując jej plik wykonywalny.
# tour-onboarding-links = These links lead to Impulse, the open-source project ASCEND is built on: its GitHub, its Discord and support for its author.
tour-onboarding-log = Coś poszło nie tak? Log tutaj pokaże dlaczego. Dołącz go przy zgłaszaniu błędu.
tour-onboarding-hotkey = Wolisz inny klawisz? Kliknij skrót moda, a potem naciśnij wybrane klawisze.
tour-onboarding-hotkeys = Skróty działają podczas gry. Żeby zmienić któryś z nich, otwórz grę i kliknij skrót moda.
tour-onboarding-settings = Otwórz Ustawienia, żeby skonfigurować nakładkę, skróty, dźwięki, język i wygląd ASCEND.
tour-onboarding-remote = Steruj modami z telefonu albo z przeglądarki w nakładce Steam.
tour-onboarding-help = Nie wiesz, co dalej? Przewodniki i odpowiedzi są tutaj, otworzysz je też klawiszem F1.
tour-map-title = Mapa
tour-map-view = Tutaj wybierasz, co widać na mapie. Ustawione filtry możesz też zapisać jako widok i wracać do nich jednym kliknięciem. Paczki również mogą zawierać własne widoki.
tour-map-menus = Kliknij wiersz prawym przyciskiem myszy, żeby pokazać tylko tę grupę, oznaczyć wszystkie jej pinezki jako znalezione albo edytować własną grupę. Kliknij prawym przyciskiem na mapę, żeby dodać tam własną pinezkę lub teleportować się, jeśli trainer na to pozwala.
tour-map-layers = Zmień styl mapy i wybierz, co ma pokazywać.
tour-map-more = W tym menu znajdziesz przypinanie w miejscu gracza, paczki i skróty mapy. Otwórz je, żeby przejść dalej.
tour-map-pin-here = Gdy gra działa, postaw pinezkę w miejscu, w którym stoisz, od razu ze zrzutem ekranu lub bez. Obie opcje mają też skróty działające w grze.
tour-map-packs = Mapa jest nieaktualna albo brakuje na niej szczegółów? Paczka od innego gracza dodaje jego pinezki, ukrywa te usunięte z gry i przesuwa te, które zmieniły miejsce. Tutaj ją zaimportujesz albo wyeksportujesz własną, żeby się nią podzielić. Paczkę możesz w każdej chwili wyłączyć, a twoje własne pinezki zostają bez zmian.
tour-map-again = Stąd możesz w każdej chwili uruchomić ten przewodnik ponownie.
answer-missing-game-title = Mojej gry nie ma na liście
answer-missing-game-body = ASCEND wyświetla gry rozpoznane z twoich launcherów. Szukaj (Ctrl K) znajduje każdą grę z trainerem, a Dodaj grę pozwala wskazać plik wykonywalny gry zainstalowanej gdzie indziej.
answer-missing-game-keywords = nie znaleziono brak lista dodaj exe wykonywalny wykryj zainstalowana
answer-hotkeys-title = Skróty nie działają
answer-hotkeys-body = Skróty działają, gdy uruchomiony jest trainer. W Ustawieniach (Skróty) sprawdź, czy są włączone; opcja „W grze” działa tylko przy aktywnym oknie gry.
answer-hotkeys-keywords = skróty klawisze klawiatura nie działa
answer-overlay-title = Nakładka się nie pojawia
answer-overlay-body = W trybie wyłącznego pełnego ekranu nakładka może się nie pokazać: przełącz grę na okno bez ramek. W opcjach gry (⋯) przełączysz tryb nakładki między „w grze” a „na wierzchu”.
answer-overlay-keywords = nakładka hud niewidoczna pełny ekran wyłączny bez ramek okno

## Wand

wand-store-maps = Mapy
wand-store-maps-hint = pinezki, regiony i ikony
wand-store-catalog = Katalog
wand-store-catalog-hint = lista gier i nazwa konta
wand-store-trainers = Trainery
wand-store-trainers-hint = listy modów
wand-store-trainer-files = Pliki trainerów
wand-store-trainer-files-hint = pliki DLL trainerów z CDN
wand-store-browser = Przeglądarka
wand-store-browser-hint = cache WebView2
wand-folder = Folder Wand
wand-folder-hint = stąd ASCEND wczytuje pliki trainerów
wand-folder-empty = w tym folderze nie ma plików trainerów Wand
wand-folder-unset = brakuje plików trainerów Wand
wand-part-files = Pliki trainerów
wand-part-files-site = Zainstaluj Wand z jego strony i zaloguj się w aplikacji (zalecane)
wand-part-files-about = Pliki Wand do uruchamiania trainerów, ok. 70 MB
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Przeglądarka Microsoft do logowania, ok. 300 MB
wand-files-unsigned = pobrany plik nie ma podpisu WeMod
wand-browser-unfinished = instalator WebView2 nie ukończył instalacji
wand-category-challenge = Wyzwania
wand-category-enemies = Wrogowie
wand-category-game = Gra
wand-category-inventory = Ekwipunek
wand-category-physics = Fizyka
wand-category-player = Gracz
wand-category-stats = Statystyki
wand-category-teleport = Teleport
wand-category-vehicles = Pojazdy
wand-category-weapons = Broń
wand-signed-out = sesja Wand wygasła: zaloguj się ponownie
wand-not-installed = nie zalogowano w Wand
wand-login-refused = błędny e-mail, nazwa użytkownika lub hasło
wand-login-unchecked = weryfikacja zabezpieczeń nie została zaakceptowana, spróbuj ponownie
wand-login-unfinished = weryfikacja zabezpieczeń nie została ukończona, spróbuj ponownie
wand-form-google = Konto utworzone przez Google nie ma jeszcze hasła: zresetuj je, żeby ustawić własne.
wand-form-wine = Albo skopiuj %APPDATA%\wemod z komputera Windows zalogowanego do Wand do ~/.local/share/ascend/Roaming/wemod i uruchom ponownie.
wand-probe-failed = test połączenia z Wand też się nie powiódł. Sprawdź połączenie i ustawienia VPN lub proxy
wand-probe-ok = test połączenia z Wand się powiódł, ale żądanie do API nie powiodło się z nieznanej przyczyny
wand-proxy-missing = w folderze Wand nie ma pliku GameLauncher.exe, zaktualizuj Wand lub ustaw jego bieżący folder
wand-proxy-failed = nie udało się przygotować gry do uruchomienia bez jej systemu anti-cheat
wand-proxy-restart = system anti-cheat gry jest uruchomiony: zamknij grę i uruchom ją z trainerem
wand-service-silent = usługa Wand nie odpowiedziała, zaktualizuj Wand lub ustaw jego bieżący folder
wand-activate-unsupported = ten trainer wymaga własnego sposobu ładowania Wand, który nie jest jeszcze obsługiwany
wand-trainer-file-missing = nie znaleziono pliku trainera (404): otwórz grę ponownie lub uruchom trainer raz w Wand

## Panel

panel-brand = ASCEND · Panel
panel-no-game = Brak otwartej gry
panel-dock-no-run = Brak sesji
panel-drawer-close = Zamknij
panel-search-clear = Wyczyść wyszukiwanie
panel-link-open = Online
panel-link-connecting = Łączenie
panel-link-lost = Offline
panel-connection-title = Połączenie
panel-connection-close = Zamknij panel połączenia
panel-connection-pairing = Aby sparować kolejne urządzenie, kliknij ikonę telefonu na pasku tytułu ASCEND i zeskanuj kod QR tym urządzeniem.
panel-connection-follows = Panel używa tego samego języka i koloru akcentu co ASCEND.
panel-placeholder-refused = Nie udało się sparować urządzenia
panel-placeholder-refused-body = Kod został już użyty, stracił ważność albo przekroczono limit prób. Zeskanuj ponownie kod QR z ASCEND.
panel-placeholder-outdated = Odśwież stronę
panel-placeholder-outdated-body = ASCEND jest już w nowszej wersji. Odśwież stronę, by wczytać aktualny panel.
panel-placeholder-reload = Odśwież
panel-placeholder-offline = Brak połączenia
panel-placeholder-offline-body = Otwórz ASCEND na komputerze, kliknij ikonę telefonu na pasku tytułu, włącz dostęp z telefonu i zeskanuj kod QR. Oba urządzenia muszą być w tej samej sieci.
panel-placeholder-connecting = Łączenie z ASCEND
panel-placeholder-pick = Wybierz grę
panel-placeholder-pick-body = Nie otwarto żadnej gry. Grę można wybrać z biblioteki.
panel-placeholder-browse = Otwórz bibliotekę
panel-library-title = Biblioteka
panel-library-close = Zamknij bibliotekę
panel-library-count = { $count ->
    [one] { $count } gra
    [few] { $count } gry
    [many] { $count } gier
   *[other] { $count } gry
}
panel-library-search = Szukaj gier
panel-library-playing = W grze
panel-library-favorites = Ulubione
panel-library-all = Wszystkie gry
panel-library-open = Otwarta
panel-library-no-match = Brak gier dla „{ $query }”
panel-library-empty = Biblioteka jest pusta.
panel-game-start = Uruchom grę i trainer
panel-game-stop = Zatrzymaj trainer
panel-game-favorite = Dodaj do ulubionych
panel-game-unfavorite = Usuń z ulubionych
panel-run-idle = Trainer wył.
panel-run-starting = Uruchamianie
panel-run-live = Trainer wł.
panel-run-stopping = Zatrzymywanie
panel-run-failed = Błąd startu
panel-sheet-none = Brak trainera
panel-sheet-none-body = Do tej gry nie ma jeszcze trainera. Gdy się pojawi, ASCEND oznaczy grę w bibliotece.
panel-sheet-pending = Ładowanie listy modów
panel-sheet-failed = Nie pobrano listy modów
panel-sheet-search = Szukaj modów
panel-sheet-start-first = Mody będą dostępne po uruchomieniu gry.
panel-sheet-no-match = Brak modów dla „{ $query }”
panel-sheet-matches = { $count ->
    [one] { $count } wynik
    [few] { $count } wyniki
    [many] { $count } wyników
   *[other] { $count } wyniku
}
panel-sheet-end = Koniec · { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
}
panel-section-mods = { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
}
panel-section-mods-on = { $count ->
    [one] { $count } mod
    [few] { $count } mody
    [many] { $count } modów
   *[other] { $count } moda
} · { $on }/{ $toggles } wł.
panel-cheat-pin = Przypnij { $name }
panel-cheat-unpin = Odepnij { $name }
panel-actions-reset = Reset
panel-actions-collect = Kolekcja
panel-actions-forget = Usuń kolekcję { $name }
panel-collect-title = Nowa kolekcja
panel-collect-tip = Do kolekcji trafią tylko włączone mody.
panel-collect-name = Nazwa
panel-collect-cancel = Anuluj
panel-collect-save = Zapisz
panel-collect-close = Zamknij
panel-control-press = Wykonaj
panel-control-apply = Ustaw
panel-control-value = { $name }: wartość
panel-control-decrease = Zmniejsz { $name }
panel-control-increase = Zwiększ { $name }
panel-control-no-options = Brak opcji
