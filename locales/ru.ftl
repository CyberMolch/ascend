## Shared

off = Выкл
on = Вкл
decrease = Уменьшить
increase = Увеличить
reveal = Показать пароль
previous = Назад
next = Вперёд
close = Закрыть
cancel = Отмена
# A number's marks: between thousands, before decimals.
number-group = { " " }
number-decimal = ,

## Tray: Windows menu words

tray-open = Открыть ASCEND
tray-stop = Остановить трейнер
tray-overlay = Оверлей
tray-quit = Выйти
# tray-hidden = ASCEND keeps running
# tray-hidden-body = It is in the notification area by the clock: its icon opens it again, its menu quits it. Settings > App can make the close button quit instead.

## Failures: a kind's words fit after "It could not be loaded:"

failure-offline = нет соединения
failure-no-browser = не установлен Microsoft Edge WebView2 Runtime
failure-signed-out = вы не вошли в аккаунт
failure-not-found = не найдено
failure-unsupported = пока не поддерживается
failure-setup-needed = не всё настроено. Откройте раздел «Общие» в настройках
failure-game-not-found = игра не найдена
failure-launch-failed = лаунчер не смог запустить игру: подробности в логе
failure-not-started = игра не запустилась вовремя: проверьте её лаунчер и попробуйте снова
failure-not-running = игру не запустили вовремя: запустите её сами и попробуйте снова
failure-external-launch = этот трейнер работает только с игрой, запущенной вами: запустите её, затем нажмите Игра + трейнер
failure-game-exited = игра закрылась раньше, чем трейнер подключился
failure-refused = запрос отклонён
failure-elevated = игра запущена от имени администратора: перезапустите ASCEND от имени администратора
failure-protected = защита игры не пускает трейнеры
failure-needs-64 = трейнеру нужна 64-битная сборка игры: запустите её
failure-needs-32 = трейнеру нужна 32-битная сборка игры: запустите её
failure-load-failed = не удалось загрузить трейнер в игру: подробности в логе
failure-trainer-failed = трейнер не запустился в игре: подробности в логе
failure-restart = игра уже запущена: закройте её, затем запустите отсюда
failure-internal = что-то пошло не так: подробности в логе
failure-place = { $why }. Проверьте раздел «Общие» в настройках

## Page

catalog-failed-tag = [ Нет каталога ]
catalog-failed = Каталог игр недоступен
catalog-failed-body = Не удалось скачать: { $why }. ASCEND повторит попытку при следующем запуске.
library-filter = поиск игр
picker-filter = название игры
# Optional selector: $count
page-search = { $count ->
    [one] поиск по { $trainers } трейнеру
    [few] поиск по { $trainers } трейнерам
    [many] поиск по { $trainers } трейнерам
   *[other] поиск по { $trainers } трейнера
}
page-search-none = поиск трейнеров
page-search-key = Ctrl K
page-add-game = Добавить игру
page-get-on = Получить в { $store }
page-add-manually = Добавить игру вручную...
page-signed-out = Вы не вошли
page-admin = Запущен от имени администратора: подключается и к играм с правами администратора
page-overlay = Оверлей
page-star = Избранное
page-folder = Открыть папку игры
page-launcher = Открыть в { $launcher }
page-source = Параметры игры
page-overlay-default = Оверлей: как в настройках
page-overlay-in-game = Оверлей: в игре
page-overlay-over = Оверлей: поверх игры
page-overlay-off = Оверлей: выключен
page-custom = .exe
page-live = В игре
page-active = { $active }/{ $total } активно
page-idle = Выкл
page-log = Лог
page-binding = Нажмите клавиши · Esc отмена · Bksp сброс
page-binding-unbind = Нажмите клавиши · Esc отмена · Bksp сброс · Del снять
page-hotkeys-on = Хоткеи вкл
page-hotkeys-off = Хоткеи выкл
disclaimer-title = Перед началом
disclaimer-lead = ASCEND не создан и не одобрен { $sources }: это неофициальное приложение для вашего аккаунта.
disclaimer-does = Что делает ASCEND
disclaimer-does-sign-in = Входит в ваш аккаунт.
disclaimer-does-ask = Получает ваши игры, трейнеры и карты из { $sources }.
disclaimer-does-download = Скачивает недостающие компоненты только по нажатию кнопки «Скачать».
disclaimer-does-local = Хранит данные входа и настройки на этом ПК.
disclaimer-not = Чего ASCEND не делает
disclaimer-not-password = Не сохраняет ваш пароль и не отправляет его никуда, кроме { $sources }.
disclaimer-not-change = Не меняет ваш аккаунт и приложение { $sources }.
disclaimer-not-analytics = Не собирает аналитику и ничего о вас не отправляет разработчикам.
disclaimer-risk = В сетевых играх за трейнеры могут заблокировать. Используйте их на свой страх и риск.
disclaimer-accept = Согласен
disclaimer-exit = Выйти
signed-out-title = Не удалось войти
signed-out-body = ASCEND не смог войти в { $sources }. Проверьте, что на этом ПК есть интернет, приложение установлено и вы вошли в аккаунт. Затем попробуйте снова: без входа трейнеры не загрузятся.
signed-out-no-browser = ASCEND подключается к { $sources } через Microsoft Edge WebView2 Runtime, но он не установлен на этом ПК. Установите его и повторите попытку: без него трейнеры не загрузятся.
signed-out-get-browser = Скачать WebView2
signed-out-retry = Повторить
signed-out-why = Причина: { $why }
signed-out-trying = Вход…
signed-out-close = Закрыть
signed-out-form-title = Вход
signed-out-unofficial = Неофициальный вход
signed-out-form-body = ASCEND не принадлежит { $sources }. Ваш пароль отправляется только в { $sources } и нигде не сохраняется.
signed-out-login = Почта или имя пользователя
signed-out-password = Пароль
signed-out-sign-in = Войти
signed-out-confirm = Подтвердите в маленьком окне, что вы человек
signed-out-no-account = Нет аккаунта?
signed-out-sign-up = Создать
signed-out-reset = Забыли пароль?
setup-title = Компоненты
setup-title-missing = Не хватает компонентов
setup-body = Эти компоненты нужны ASCEND для входа и запуска трейнеров.
setup-missing = Нет на этом ПК
setup-download = Скачать
setup-update = Обновить до { $version }
setup-cancel = Отмена
setup-retry = Повторить
setup-why = Причина: { $why }
setup-installing = Установка…
setup-progress = { $done } из { $total } МБ
setup-progress-open = { $done } МБ
setup-check = Проверить обновления
setup-checking = Проверка…
setup-current = Всё обновлено
setup-open = Открыть
page-minimize = Свернуть
page-maximize = Развернуть
page-restore = Восстановить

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

library-favorites = Избранное
library-games = Игры
library-no-match = Игр не найдено
library-add = + Игра
library-add-game = Добавить игру
library-resize = Изменить ширину списка игр
library-live = В игре
library-scanning-tag = [ Поиск ]
library-scanning = Поиск установленных игр
library-scanning-body = Сверяем игры из ваших лаунчеров с каталогом.
library-empty-tag = [ Нет игр ]
library-empty = Установленные игры не найдены
library-empty-body = ASCEND ищет в Steam, Epic, GOG, Ubisoft, Xbox, Rockstar и EA только игры с трейнерами.
library-source-exe = EXE  { $file }
library-source-add = + .exe
library-source-change = Сменить .exe
library-source-remove = Убрать .exe
library-source-trainer = Сменить трейнер...
library-source-own-trainer = Свой трейнер
library-source-version = Версия
library-version-row = { $date } · { $count ->
    [one] { $count } мод
    [few] { $count } мода
    [many] { $count } модов
   *[other] { $count } мода
}
library-version-latest = { $date } · { $count ->
    [one] { $count } мод
    [few] { $count } мода
    [many] { $count } модов
   *[other] { $count } мода
} · последняя
library-version-loading = Загрузка...
library-version-none = Список версий пуст

## Picker

picker-title = Добавить игру
picker-owned = Нашлось несколько игр. Выберите свою
picker-unowned = Игра не нашлась в каталоге. Введите название
picker-in-library = { $store }  В библиотеке
picker-prompt = Выберите .exe игры
picker-trainer-title = Выберите трейнер
picker-trainer = Сначала другие магазины, потом по названию: трейнер для другой версии может не подойти
picker-in-use = Используется
picker-find-title = Найти игру
picker-find = Все трейнеры по названию · ↑ ↓ выбрать, Enter открыть

## Cheats

cheats-failed-tag = [ Нет данных ]
cheats-failed = Не удалось загрузить список читов
cheats-failed-body = Не удалось скачать: { $why }. ASCEND попробует снова, когда вы откроете игру.
cheats-filter = поиск модов
cheats-pinned = Закреплённые
cheats-kept = После первой загрузки список сохранится на диске.
cheats-notes = Прочтите перед игрой
cheats-no-trainer-tag = [ Нет трейнера ]
cheats-no-trainer = Трейнера для { $game } пока нет
cheats-no-trainer-body = Для этой игры пока нет трейнера. Когда он появится, ASCEND отметит игру в библиотеке.
cheats-other-store = Для этого магазина трейнера пока нет, но он есть у версии из { $store }. Версии в разных магазинах могут отличаться, поэтому он может не подойти.
cheats-use-trainer = Использовать трейнер { $store }
cheats-other-trainer = Другой трейнер...
cheats-not-installed = Не установлена · добавьте игру, чтобы включать моды
cheats-loading-tag = [ Загрузка ]
cheats-loading = Загрузка списка читов
# Optional selector: $count
cheats-shown = { $count ->
    [one] { $shown } мод
    [few] { $shown } мода
    [many] { $shown } модов
   *[other] { $shown } мода
}
cheats-no-match = Моды не найдены
cheats-updated = Игра обновлена
cheats-updated-body = Трейнер пока не поддерживает эту версию игры. Некоторые моды могут не работать до обновления трейнера.
cheats-set = Ввод
cheats-set-done = OK
cheats-execute = Применить
cheats-execute-done = Готово
cheats-save = Сохранять
# Optional selector: $count
cheats-saved = Сохранено { $saved }
cheats-save-tip = Моды, которые вы оставите включёнными, снова заработают при следующем запуске трейнера.
cheats-reset = Сброс
cheats-no-collections = Нет коллекций
cheats-collect-tip = В коллекцию попадут все включённые моды.
cheats-edit = Изменить
cheats-delete = Удалить
cheats-name-field = название
cheats-cancel = Отмена
cheats-name = Название
cheats-icon = Иконка
# Optional selector: $count
cheats-collection-mods = { $count ->
    [one] { $mods } мод
    [few] { $mods } мода
    [many] { $mods } модов
   *[other] { $mods } мода
}
cheats-edit-collection = Изменить коллекцию
cheats-new-collection = Новая коллекция
cheats-pin = Закрепить
cheats-unpin = Открепить

## Hotkeys

hotkeys-press-keys = Нажмите клавиши
hotkeys-off = Выкл
hotkeys-in-game = В игре
hotkeys-global = Везде
hotkeys-enabled = Хоткеи
hotkeys-enabled-hint = хоткеи модов, пока запущен трейнер
hotkeys-works-in = Где работают
hotkeys-works-in-hint = «В игре» — только пока окно игры на переднем плане
hotkeys-bind-hint = Esc отмена · Bksp сброс · Del снять
hotkeys-clash = { $keys } уже занято: { $name }
hotkeys-clash-overlay = { $keys } зарезервировано для оверлея
hotkeys-keep = Оставить оба
hotkeys-rebind = Переназначить
hotkeys-shared-tip = у другого мода такой же хоткей: сработают оба

## Trainer

trainer-none = Нет трейнера
trainer-mods = { $count ->
    [one] { $count } мод
    [few] { $count } мода
    [many] { $count } модов
   *[other] { $count } мода
}
trainer-from = Трейнер { $store }
trainer-version = v{ $version }
trainer-version-unknown = Версия неизвестна
trainer-not-installed = Не установлена
trainer-update-pending = Нужно обновление
trainer-sessions = { $count ->
    [one] { $count } сессия
    [few] { $count } сессии
    [many] { $count } сессий
   *[other] { $count } сессии
}
trainer-played-min = { $count } мин в игре
# Optional selector: $count
trainer-played-hours = { $hours } ч в игре

## Run

run-no-cheats = список читов не загружен
run-preparing = Подготовка трейнера
run-launching = Запуск игры
run-waiting = Ожидание игры
run-attaching = Подключение трейнера
run-stopping = Остановка трейнера
run-stop = Стоп
run-launch = Игра + трейнер
run-enter = Enter
run-session = Сессия
run-last-session = Прошлая сессия
run-active = Активно
run-hotkeys = Хоткеи
run-idle = Моды станут доступны после запуска трейнера
run-unconfirmed-title = Игра обновлена
run-unconfirmed-body = Трейнер пока не поддерживает эту версию игры. Некоторые моды могут не работать до обновления трейнера. Всё равно запустить?
run-unconfirmed-skip = Запускать всегда
run-ask-cancel = Отмена
run-unconfirmed-play = Всё равно запустить
run-unconfirmed-ask = Спрашивать после обновления игры
run-unconfirmed-ask-hint = спрашивать перед запуском, если версия игры новее той, что поддерживает трейнер
run-outside-title = Запустите игру сами
run-outside-body = Этот трейнер подключается только к игре, запущенной вне ASCEND, а игра не запущена. Запустите её, дождитесь загрузки, затем нажмите Игра + трейнер.
run-outside-start = Запустить игру
run-elevate-title = Игра запущена от имени администратора
run-elevate-body = Чтобы подключиться к игре (включая хоткеи и оверлей), ASCEND тоже нужно запустить от имени администратора.
run-elevate-restart = Перезапустить от имени администратора
run-rival-wait = Ожидание закрытия { $app }
run-rival-close = Закрыть { $app }
run-rival-elevated = Приложение { $app } запущено от имени администратора: закройте его вручную и запустите снова

## Map

teleport-failed = Сбой телепорта: { $why }
map-failed-tag = [ Нет карты ]
map-failed = Карта недоступна
map-failed-body = Не удалось загрузить: { $why }.
map-title = Карта
map-none = Для этой игры нет интерактивной карты
map-link = Привязать карту
map-unlink = Отвязать карту
map-link-title = Привязать карту
map-link-caption = Выберите свою игру из списка
map-link-empty = Карт для игры с таким названием нет.
map-refresh = Обновить
map-tour = Тур по карте
map-data = Данные
map-import-from = Импорт из { $source }
map-loading-tag = [ Загрузка ]
map-loading = Загрузка карты
map-loading-body = После первой загрузки точки и тайлы сохранятся на диске.
map-search = место, группа или ключевое слово
map-search-in = искать здесь
map-search-key = Ctrl F
map-search-clear = Очистить поиск
map-unfinished = Карту ещё дополняют: некоторых точек пока нет, а положение других может измениться.
map-view = Вид
map-view-everything = Всё
map-view-nothing = Ничего
map-view-custom = Выборочно
map-view-count = { $view } ({ $count })
map-my-views = Мои виды
map-view-save-current = Сохранить текущий как вид…
map-view-rename = Переименовать
map-view-delete = Удалить
map-view-changed = Вид изменён
map-view-reset = Сбросить
map-view-update = Обновить
map-view-save-new = Сохранить как новый…
map-view-show-only = Показать только это
map-view-show-all = Показать всё
map-view-save = Сохранить вид
map-view-rename-title = Переименовать вид
map-view-name = Название
map-view-cancel = Отмена
map-view-keeps = Что сохраняется
map-view-groups = Группы на карте
map-view-found = Фильтр «Найдено»
map-view-all = Все
map-view-none = Нет
map-view-some = { $names } ({ $shown } из { $all })
map-view-kept = Сохраняются отдельно для каждой карты, на этом ПК.
map-found = Найдено
map-found-count = Найдено
map-found-in = Найдено · { $group }
map-found-percent = · { $percent }%
map-mark-found = Отметить как найденную
map-mark-all-found = Отметить все как найденные
map-clear-found = Сбросить найденные
map-unfound = Не найдено
map-back = Ко всем группам
map-on-map = На карте
map-teleport = Телепорт
map-teleportable-only = Только с телепортом
map-teleport-here = Телепорт сюда
map-teleport-height = Высота телепорта
map-teleport-height-hint = Добавляется к высоте телепорта к точкам и местам карты, в единицах игры
map-pin-here = Точка здесь
map-pin-shot = Точка со скриншотом
map-confirm-teleport = Подтвердить телепорт
map-delete-pin = Удалить точку
map-delete-pin-hint = Удаляет её из «Моих точек»
map-confirm-delete = Подтвердить удаление
map-confirm-delete-hint = Нажмите ещё раз, чтобы удалить навсегда
map-add-pin = Поставить свою точку здесь
map-my-pin = Моя точка
map-my-pins = Мои точки
# Optional selector: $count
map-pin-name = Моя точка { $number }
map-name-field = название точки
map-note-field = заметка
map-no-pins = Щёлкните правой кнопкой по карте, чтобы поставить точку.
map-group = Группа
map-group-none = Без группы
map-group-pick = Выберите группу
map-group-search = Найти группу
map-built-in = Встроенные
map-my-map = Моя карта
map-mine = Моё
map-group-new-in = Новая группа в «{ $category }»…
map-category-new = Новая категория…
map-group-new = Новая группа
map-group-name = Название
map-group-category = Категория
map-category-name = Название новой категории
map-group-color = Цвет
map-group-color-follows = Как у категории
map-group-cancel = Отмена
map-group-save = Сохранить группу
map-icon = Иконка
map-icon-pick = Выберите иконку
map-icon-search = Найти иконку
map-icon-default = По умолчанию
map-icon-upload = Загрузить…
map-my-icons = Мои иконки
map-my-icon = Моя иконка
map-regions = Регионы
map-layer-regions = Регионы
# Optional selector: $count
map-places = { $count ->
    [one] { $places } точка
    [few] { $places } точки
    [many] { $places } точек
   *[other] { $places } точки
}
map-no-matches = Ничего не найдено. Попробуйте поискать по группе или сократить запрос.
map-show-more = Показать ещё { $count }
map-nearby = Рядом
map-copy = Копировать
map-copied = Скопировано
map-hide-group = Скрыть всю группу «{ $group }» на карте
map-hide-group-hint = Вернуть можно переключателем «На карте» в списке группы
map-this-pin = Эта точка
map-pin-hide = Скрыть эту точку
map-pin-hide-hint = Убирает с карты и из счётчиков
map-pin-unhide = Показать эту точку
map-pin-unhide-hint = Возвращает на карту и в счётчики
map-pin-copy = Сделать свою копию
map-pin-copy-hint = Скрывает оригинал и добавляет вашу копию в ту же группу
map-add-media = Добавить медиа
map-media-remove = Удалить
map-hidden-pins = Скрытые точки
map-pin-drag = Перенос: Alt + перетащить
map-video = Видео
map-photo = Фото
map-layer-labels = Названия мест
map-layer-clusters = Группы близких точек
map-layer-mini-clusters = Также на миникарте
map-layer-rises = Высоты рядом
map-axis-x = X
map-axis-y = Y
map-axis-z = Z
map-open = Открыть карту
map-sidebar = Боковая панель
map-media = Медиа
map-follow = Следовать за игроком
map-zoom-in = Приблизить
map-zoom-out = Отдалить
map-layers = Слои
map-style = Стиль карты
map-show-on-map = Показать на карте
map-more = Ещё
map-keys-game = Когда игра на переднем плане
map-pin-off = Запустите игру, чтобы поставить точку на своём месте
map-follow-off = Запустите игру, чтобы следовать за игроком
map-teleport-off = Запустите игру для телепорта
map-this-spot = Это место
map-pin-name-new = Моя точка { $number }
map-teleported = Телепорт выполнен
map-pin-deleted = Точка удалена
map-imported = Импортировано
map-import-counts = Найдено: { $found } · новых точек: { $added } · обновлено: { $updated }
map-import-failed = Не удалось импортировать: { $why }
map-pack-export = Экспорт пака…
map-pack-import = Импорт пака…
map-pack-export-title = Экспорт пака
map-pack-import-title = Импорт пака
map-pack-name = Название
map-pack-author = Автор
map-pack-description = Описание
map-pack-holds = Содержимое
map-pack-counts = Точек: { $pins } · групп: { $groups } · категорий: { $categories } · скрыто: { $hidden }
map-pack-size = Размер около { $size }
map-pack-with-progress = С моим прогрессом
map-pack-with-views = С моими видами ({ $count })
map-pack-views = Видов: { $count }
map-pack-take-progress = С прогрессом из пака (найденное только добавляется)
map-pack-save = Экспортировать…
map-pack-take = Импортировать
map-pack-restore = Восстановить
map-pack-cancel = Отмена
map-pack-pick = Выберите пак
map-pack-file = Пак карты
map-pack-saved = Пак экспортирован
map-pack-not-saved = Не удалось экспортировать: { $why }
map-pack-taken = Пак импортирован
map-pack-restored = Моя карта восстановлена
map-pack-unreadable = Это не пак, или файл повреждён
map-pack-by = Автор: { $author } · ревизия { $revision }
map-pack-revision = Ревизия { $revision }
map-pack-elsewhere = Этот пак для карты «{ $map }»: откройте её, чтобы импортировать.
map-pack-own = Ваш собственный экспорт: «Моя карта» вернётся к этой версии.
map-pack-newer = Обновит установленный пак (ревизия { $revision }).
map-pack-older = Старше установленного пака (ревизия { $revision }).
map-pack-same = Эта ревизия уже установлена.
map-pack-remove = Удалить пак
map-pack-remove-again = Нажмите ещё раз, чтобы удалить
map-pack-not-removed = Не удалось удалить: { $why }
map-pack-pin-copy-hint = Копию можно менять, а эта точка останется в паке
map-pin-show-anyway = Всё равно показать
map-pin-show-anyway-hint = Вернёт на карту, хотя пак её скрывает
map-pin-hidden-by = Скрыли: { $who }
map-hidden-by-you = вы
map-actions = Действия
map-group-new-here = Новая группа здесь…
map-show-all = Показать все
map-hide-all = Скрыть все
map-group-show = Показать на карте
map-group-hide = Скрыть на карте
map-mark-unfound = Отметить как не найденную
map-group-edit = Изменить группу…
map-group-edit-title = Изменить группу
map-group-delete = Удалить группу…
map-group-delete-title = Удалить группу
map-group-delete-ask = Удалить группу «{ $name }»? Её точки останутся в «Моих точках».
map-category-edit = Изменить категорию…
map-category-new-title = Новая категория
map-category-edit-title = Изменить категорию
map-category-save = Сохранить категорию
map-category-delete = Удалить категорию…
map-category-delete-title = Удалить категорию
map-category-delete-ask = Удалить категорию «{ $name }» и её группы? Их точки останутся в «Моих точках».
map-pin-delete = Удалить точку…
map-pin-delete-ask = Удалить «{ $name }» навсегда?
map-delete = Удалить
map-pack-turn-on = Включить
map-pack-turn-off = Выключить
map-pack-remove-menu = Удалить пак…
map-pack-remove-ask = Удалить пак «{ $name }»? Отметки о найденных точках останутся.
map-pack-remove-yes = Удалить
map-fold-all = Свернуть всё
map-unfold-all = Развернуть всё
map-new = Новое
map-list-which = Какие точки
map-list-all = Все
map-list-from-packs = Из паков
map-pack-details = Подробнее…
map-pack-compare = Сравнить на карте
map-compare-original = Оригинал
map-compare-with-packs = С паками
map-pack-changes = Что меняет этот пак
map-pack-added = Добавлено
map-pack-hidden = Скрыто
map-pack-replaced = Заменено копиями из пака
map-pack-files = Файлы
map-pack-in-group = { $category } / { $group }
map-pack-groups-pins = { $groups ->
    [one] { $groups } группа
    [few] { $groups } группы
    [many] { $groups } групп
   *[other] { $groups } группы
} · { $pins ->
    [one] { $pins } точка
    [few] { $pins } точки
    [many] { $pins } точек
   *[other] { $pins } точки
}
map-pack-pins = { $count ->
    [one] { $count } точка
    [few] { $count } точки
    [many] { $count } точек
   *[other] { $count } точки
}
map-pack-files-count = { $icons ->
    [one] { $icons } иконка
    [few] { $icons } иконки
    [many] { $icons } иконок
   *[other] { $icons } иконки
} · { $media ->
    [one] { $media } медиафайл
    [few] { $media } медиафайла
    [many] { $media } медиафайлов
   *[other] { $media } медиафайла
}
map-with-key = { $name } ({ $key })
map-keys-map = На карте
map-find = Поиск
map-sidebar-key = Ctrl B
map-follow-key = F
map-found-key = M
map-teleport-key = T
map-media-turn = Переключить медиа
map-media-turn-key = Shift ← →

## Overlay

overlay-dock-mods = Моды
overlay-dock-map = Карта
overlay-dock-session = Сессия
overlay-dock-minimap = Миникарта
overlay-minimap-tag = [ Миникарта ]
overlay-no-live-map = Нет миникарты
overlay-no-live-map-hint = Миникарта следует за вами, если у игры есть карта, а запущенный трейнер умеет отслеживать ваше положение.
overlay-mode = Режим
overlay-mode-hint = в режиме «В игре» оверлей рисуется прямо в изображении игры, если игра это позволяет, и фокус остаётся у игры
overlay-mode-over = Поверх игры
overlay-mode-in-game = В игре
overlay-unavailable = Внутриигровой оверлей недоступен
overlay-unavailable-body = Похоже, внутриигровой оверлей недоступен для этой игры под Proton. Используйте пульт: на телефоне или в браузере оверлея Steam (Shift+Tab).
overlay-unavailable-off = Выключить оверлей для этой игры
overlay-unavailable-ok = OK
overlay-hotkey = Хоткей
overlay-hotkey-hint = сочетание Ctrl, Shift, Alt или Win с одной клавишей, не занятое другими приложениями или модами; работает, только пока окно игры на переднем плане
overlay-minimap-hotkey = Хоткей миникарты
overlay-minimap-hotkey-hint = показывает и скрывает миникарту; работает, только пока окно игры на переднем плане
overlay-zoom-in-hotkey = Приблизить
overlay-zoom-in-hotkey-hint = приближает миникарту; работает, только пока окно игры на переднем плане
overlay-zoom-out-hotkey = Отдалить
overlay-zoom-out-hotkey-hint = отдаляет миникарту; работает, только пока окно игры на переднем плане
overlay-settings = Настройки оверлея
overlay-exclusive-title = Полный экран
overlay-exclusive-body = В режиме «Полный экран» оверлей может не появиться, а игра — свернуться. Выберите «Окно без рамки» в настройках графики игры.
overlay-exclusive-chip = Полный экран: выберите окно без рамки
overlay-exclusive-skip = Больше не показывать
overlay-exclusive-ok = OK
overlay-exclusive-ask-hint = спрашивать, когда оверлей открывается поверх игры в режиме «Полный экран»

## Settings

settings = Настройки
settings-appearance = Оформление
settings-overlay = Оверлей
settings-hotkeys = Хоткеи
settings-app = Общие
settings-resources = Ресурсы
settings-plugins = Плагины
settings-about = О программе
accent = Акцент
accent-hint = выделяет активный трейнер
sidebar = Боковая панель
sidebar-hint = что показывать слева от названия игры
sidebar-number = Номер
sidebar-thumbnail = Миниатюра
panels = Панели
panels-hint = карта и сессия над модами или рядом с ними
panels-top = Сверху
panels-side = Сбоку
banner = Баннер игры
banner-hint = обложка игры за её названием
language = Язык
language-hint = язык интерфейса ASCEND
language-system = Системный
language-option = { $name } ({ $percent }%)
language-override = Свой перевод
language-folder = Открыть папку
language-folder-tip = Открыть папку locales с файлами переводов
language-export = Экспорт
language-export-tip = Сохранить файл этого языка, чтобы перевести недостающее; существующий не перезаписывается
language-reload = Перезагрузить
language-reload-tip = Перезагрузить файлы переводов с диска
close-to-tray = Сворачивать в трей
close-to-tray-hint = крестик скроет окно; чтобы выйти, воспользуйтесь значком в трее
hide-from-capture = Скрыть при захвате
hide-from-capture-hint = окно ASCEND не попадёт на скриншоты, записи и трансляции
hide-from-capture-inside = оверлей внутри игры — часть картинки игры: скрывается только окно ASCEND, а не то, что оно рисует внутри игры
folder-path = путь к папке
folder-select = Выберите папку
folder-choices = Найденные папки
settings-sounds = Звуки
sounds-toggle-on = Включение
sounds-toggle-on-hint = звук с повышением тона при включении мода
sounds-toggle-off = Выключение
sounds-toggle-off-hint = звук с понижением тона при выключении мода
sounds-slider = Ползунки
sounds-slider-hint = щелчок на каждом делении, пока вы двигаете ползунок
sounds-number = Числа
sounds-number-hint = щелчок при изменении значения
sounds-button = Кнопки
sounds-button-hint = щелчок при нажатии кнопки мода
sounds-selection = Выбор
sounds-selection-hint = звук при смене варианта
sounds-listen = Прослушать
sounds-choose = Выбрать свой WAV-файл
sounds-reset = Вернуть встроенный звук
sounds-refused = не WAV-файл или больше 1 МБ
sounds-prompt = Выберите WAV-файл

## Look

look-preset = Пресеты
look-preset-hint = загрузить или сохранить оформление
look-preset-default = По умолчанию
look-preset-web = Веб
look-name = Название
look-save = Сохранить
look-rename = Переименовать
look-delete = Удалить
look-refused-name = Введите название
look-refused-full = Слишком много сохранённых тем: удалите одну
look-refused-big = Слишком большой размер для сохранения
look-accent-auto = Авто
look-mode = Режим
look-mode-hint = тёмный или светлый
look-mode-dark = Тёмный
look-mode-light = Светлый
look-style = Стиль
look-style-hint = мягкий или в стиле HUD с рамками и заглавными буквами
look-style-soft = Мягкий
look-style-hud = HUD
look-surface = Поверхность
look-surface-hint = как панели отображаются поверх страницы
look-surface-flat = Плоская
look-surface-subtle = Лёгкая
look-surface-glass = Стекло
look-stage = Фон
look-stage-hint = что находится позади всего
look-stage-plain = Однотонный
look-stage-clean = Чистый
look-stage-noisy = С шумом
look-stage-grid = Сетка
look-stage-image = Изображение
look-stage-video = Видео
look-media = Файл
look-media-none = Файл не выбран
look-media-choose = Выбрать файл
look-blur = Размытие
look-blur-hint = поверх изображения, в px
look-fps = Макс. FPS
look-fps-hint = кадров в секунду при воспроизведении видео
look-dim = Затемнение
look-dim-hint = насколько цвет страницы перекрывает фон
look-density = Плотность
look-density-hint = сколько места занимают элементы
look-density-compact = Компактная
look-density-comfortable = Обычная
look-density-spacious = Просторная
look-motion = Анимация
look-motion-hint = насколько подвижен интерфейс
look-motion-none = Выкл
look-motion-reduced = Уменьшенная
look-motion-full = Полная
look-theme = Тема
look-layout = Макет
look-color = Цвет
look-details = Детали
look-advanced = Дополнительно
look-lightness = Светлота акцента
look-lightness-hint = насколько светлый выбранный цвет
look-chroma = Насыщенность акцента
look-chroma-hint = насколько яркий цвет
look-hue = Оттенок акцента
look-hue-hint = положение на цветовом круге
look-contrast = Контраст
look-contrast-hint = насколько чётко выделяются текст и контуры
look-ground = Основа
look-ground-hint = светлота страницы
look-lift = Подъём
look-lift-hint = насколько панели выделяются над страницей
look-pop-lift = Подъём меню
look-pop-lift-hint = то же самое для меню и диалогов
look-tint = Оттенок
look-tint-hint = оттенок акцента в серых тонах
look-veil = Вуаль
look-veil-hint = собственный цвет поверх того, что сзади
look-frost = Матовость
look-frost-hint = размытие позади, в px
look-pop-veil = Вуаль меню
look-pop-veil-hint = то же самое для меню и диалогов
look-pop-frost = Матовость меню
look-pop-frost-hint = и их размытие
look-lens = Линза
look-lens-hint = насколько сильно край искажает фон
look-radius = Скругление
look-radius-hint = насколько скруглены углы, в px
look-text = Размер текста
look-text-hint = основной текст, в px
look-nose = Указатель
look-nose-hint = всплывающее окно указывает на свою цель
look-font = Шрифт интерфейса
look-mono = Моноширинный шрифт
look-font-default = По умолчанию
look-font-list = Установленные шрифты
look-colors = Цвета
look-colors-hint = #RRGGBB, оставьте пустым для автоподбора
look-color-page = Страница
look-color-text = Текст
look-color-success = Успех
look-color-warning = Внимание
look-color-danger = Опасность
look-color-info = Инфо
look-color-unset = Авто
look-file = Файл темы
look-file-hint = тема в формате JSON
look-copy = Копировать JSON
look-paste = Вставить JSON
look-reset = Сброс

## Remote

remote = Пульт управления
remote-open = Пульт управления ASCEND с телефона
remote-switch = Доступ с телефона
remote-hint = телефон и ПК должны быть в одной сети
remote-address = Адрес
remote-address-hint = наведите камеру телефона на QR-код: он одноразовый и обновляется каждые пять минут
remote-failed = не удалось найти сетевой адрес для подключения
remote-devices = Устройства
remote-devices-hint = телефоны и браузеры с доступом к пульту; удаление сразу отключит устройство
remote-no-devices = устройств пока нет
remote-device = устройство { $number }
remote-unknown-device = Браузер
remote-revoke = Удалить
remote-trust = HTTP не шифрует данные: их может увидеть любой в этой сети. Подключайтесь только в сетях, которым доверяете.
remote-blocked = Брандмауэр Windows блокирует телефоны
remote-blocked-body = Разрешите ASCEND доступ в частных сетях: Windows запросит права администратора.
remote-allow = Разрешить в брандмауэре
remote-allowing = Ожидание ответа Windows
remote-allow-failed = Правило брандмауэра не добавлено: подробности в логе.
remote-public = Эта сеть настроена как общедоступная
remote-public-body = Windows блокирует телефоны в общедоступной сети: сделайте её частной, если доверяете ей.
remote-network-settings = Параметры сети
remote-tips = Если телефон не подключается
remote-tip-network = Подключите телефон к той же сети, что и ПК. Не используйте мобильный интернет, гостевую сеть Wi-Fi или VPN.
remote-tip-firewall = Брандмауэр Windows может заблокировать ASCEND без предупреждения, особенно в общедоступной сети. Сделайте сеть частной или добавьте ASCEND в список разрешённых приложений: «Безопасность Windows» → «Брандмауэр и защита сети» → «Разрешить работу с приложением через брандмауэр».
remote-tip-isolation = Некоторые роутеры не дают устройствам в Wi-Fi видеть друг друга. Отключите изоляцию клиентов (AP Isolation) в настройках роутера или попробуйте другую сеть.
remote-note-changed = Список изменился. Попробуйте ещё раз.
remote-note-not-live = Сначала запустите игру.
remote-note-busy = Уже идёт сессия или трейнер ещё не готов.
remote-note-nothing-on = Сначала включите хотя бы один мод.
remote-note-name = Сначала назовите коллекцию.
remote-note-full = Слишком много коллекций для этого трейнера.

## Plugins

plugins-install = Установить
plugins-install-hint = выберите папку или .zip с manifest.json и подтвердите доступ плагина к сайтам
plugins-folder = Папка
plugins-zip = ZIP
plugins-pick-folder = Выберите папку плагина
plugins-pick-zip = Выберите .zip плагина
plugins-none = плагинов нет
plugins-approve-title = Установить { $name } { $version }?
plugins-replaces = заменяет версию { $version }
plugins-hosts = Загрузки с
plugins-links = Ссылки на
plugins-no-hosts = нет адресов
plugins-new = Новый
plugins-sandbox = Плагин работает в песочнице: доступ есть только к адресам из списка. Устанавливайте только плагины, которым доверяете.
plugins-approve = Разрешить
plugins-cancel = Отмена
plugins-version = версия { $version }, занимает { $size }
plugins-remove = Удалить
plugins-value = значение

## Resources

media-pictures = Изображения
media-pictures-hint = обложки игр и картинки к точкам на карте
media-tiles = Тайлы карт
media-tiles-hint = фрагменты карт, которые вы открывали
media-videos = Видео
media-videos-hint = ролики для точек на карте
resources-reading = Считаем объём...
resources-in-use = Занято
resources-in-use-hint = всё, что ASCEND хранит на этом ПК
resources-clear = Очистить
resources-on-restart = При перезапуске
resources-clears-on-restart = Очистится при перезапуске
resources-clear-caches = Очистить весь кэш
resources-clear-caches-hint = данные из списка ниже останутся
resources-clear-all = Очистить всё
resources-limit = Лимит медиа
resources-limit-hint = при превышении лимита первыми удалятся медиафайлы, которые дольше всего не использовались
resources-limit-500m = 500 МБ
resources-limit-1g = 1 ГБ
resources-limit-2g = 2 ГБ
resources-limit-5g = 5 ГБ
resources-limit-none = Нет
resources-kept = Вне кэша
resources-progress = Прогресс на картах
resources-progress-hint = какие точки вы нашли и какие добавили сами
resources-hotkeys = Хоткеи
resources-hotkeys-hint = назначенные вами сочетания клавиш
resources-logs = Логи
resources-logs-hint = до двух файлов; их можно открыть в разделе «Лог»
resources-bytes = { $size } Б
resources-kilobytes = { $size } КБ
resources-megabytes = { $size } МБ
resources-gigabytes = { $size } ГБ

## Log

log-title = Лог
log-error = Error
log-warn = Warn
log-info = Info
log-debug = Debug
log-filter = поиск по логу
log-follow = Автопрокрутка
log-copy-all = Копировать всё
log-copy = Копировать { $count }
log-copied = Скопировано
log-clear = Очистить
log-folder = Папка
log-detail-empty = Нажмите на строку, чтобы прочитать и выделить всю запись

## About

about-version = Версия { $version }
# about-tagline = Based on Impulse · free and open source (GPL-3.0)
# about-intro = ASCEND – Game Control Suite is a new interface for Impulse, the free and open-source trainer client by kitbyte. Every feature is Impulse's own: ASCEND adds none and keeps its GPL-3.0 license.
# about-github = Impulse on GitHub
# about-github-hint = the open-source project ASCEND is built on: its code, its license and its history
about-star = Звезда
about-discord = Discord
# about-discord-hint = the Impulse community: questions, game and feature requests, chat
about-join = Войти
about-bug = Нашли ошибку?
about-bug-hint = создайте issue: что случилось и что ожидалось. Поможет Лог из строки состояния
about-report = Сообщить
# about-support = Support the Impulse author
# about-support-hint = Impulse is free and open source; a coffee funds its next update
about-coffee = Угостить кофе
# about-contact = Contact the Impulse author
# about-contact-hint = for Impulse itself, or something private: { $address }
about-email = Почта
alpha = Альфа
plugins-alpha-hint = плагины экспериментальные: формат может измениться, а плагин может перестать работать после обновления
remote-copy = скопировать адрес

## Updates

update-title = Обновления
update-state-idle = версия { $version }
# update-state-no-feed = version { $version } · no update channel is set up for this build
update-state-current = у вас последняя версия, { $version }
update-state-skipped = версия { $version } пропущена: Проверить предложит её снова
update-state-checking = проверяем обновления...
update-state-available = доступна версия { $version }
update-state-downloading = скачиваем { $version }...
update-state-ready = версия { $version } готова: перезапустите ASCEND, чтобы установить её
update-check-failed = не удалось связаться со списком релизов
update-install-failed = не удалось установить обновление
update-check = Проверить
update-changelog = Что нового
update-channel = Канал обновлений
update-channel-hint = пре-релизы приходят раньше и могут быть нестабильны; возврат на стабильный канал никогда не понижает версию
update-channel-stable = Стабильный
update-channel-pre = Пре-релиз
update-auto = Проверять обновления
update-auto-hint = при запуске и раз в несколько часов; запрашивается только список релизов, ничего о вас не отправляется
update-title-available = Доступно обновление
update-title-new = Что нового в { $version }
update-from-to = с { $current } на { $latest }
update-later = Позже
update-skip = Пропустить эту версию
update-restart = Перезапустить
update-close = Закрыть
update-busy = работает трейнер: обновление установится, когда вы закроете ASCEND
update-no-notes = описания релиза нет
update-chip-available = Обновление { $version }
update-chip-downloading = Скачивание...
update-chip-ready = Перезапуск для обновления
update-changelog-hint = что изменилось в каждой версии
update-open = Открыть

## Help

help = Справка
help-filter = поиск по справке
help-tour = Тур
help-start = Начать
help-no-match = Ничего не найдено: спросите в Discord
tour-next = Далее
tour-done = Готово
tour-back = Назад
tour-skip = Пропустить шаг
tour-exit = Завершить тур
tour-missing = Этого элемента нет на экране: пропустите шаг или завершите тур.
tour-onboarding-title = Начало работы
tour-onboarding-keywords = старт начало основы обзор где тур добро пожаловать
tour-onboarding-search = Здесь можно найти любую игру с трейнером. Или просто нажмите Ctrl K где угодно в окне.
tour-onboarding-add = Игры нет в списке? Добавьте её вручную, указав .exe файл.
# tour-onboarding-links = These links lead to Impulse, the open-source project ASCEND is built on: its GitHub, its Discord and support for its author.
tour-onboarding-log = Что-то пошло не так? Причина будет здесь, в логе. Прикладывайте его, когда сообщаете об ошибке.
tour-onboarding-hotkey = Хотите другую клавишу? Нажмите на хоткей мода и задайте нужное сочетание.
tour-onboarding-hotkeys = Хоткеи работают, пока запущена игра. Чтобы изменить их, откройте игру и нажмите на хоткей мода.
tour-onboarding-settings = В настройках можно настроить оверлей, хоткеи, звуки, язык и оформление ASCEND.
tour-onboarding-remote = Управляйте модами с телефона или через браузер в оверлее Steam.
tour-onboarding-help = Нужна помощь? Туры и ответы всегда здесь, а также открываются по клавише F1.
tour-map-title = Карта
tour-map-view = Выбирайте, что показывать на карте, или сохраните настроенные фильтры как вид, чтобы возвращаться к ним в один клик. Паки тоже могут добавлять свои виды.
tour-map-menus = Нажмите правой кнопкой по строке, чтобы оставить только эту группу, отметить все её точки найденными или изменить свою группу. Нажмите правой кнопкой по карте, чтобы поставить точку или телепортироваться туда, если трейнер это умеет.
tour-map-layers = Меняйте стиль карты и выбирайте, что на ней показывать.
tour-map-more = В этом меню находятся точки на вашем месте, паки и горячие клавиши карты. Откройте его, чтобы продолжить.
tour-map-pin-here = Пока запущена игра, можно поставить точку там, где вы находитесь, при желании со скриншотом. Для обоих действий есть хоткеи, которые работают и в игре.
tour-map-packs = Карта устарела или на ней не хватает мелочей? Пак от другого игрока добавит его точки, скроет исчезнувшие из игры и сдвинет сместившиеся. Импортируйте чужой пак здесь или экспортируйте свой, чтобы поделиться. Пак можно выключить в любой момент, и ваши собственные точки останутся на месте.
tour-map-again = Этот тур можно пройти снова отсюда в любой момент.
answer-missing-game-title = Моей игры нет в списке
answer-missing-game-body = ASCEND показывает игры, которые находит в ваших лаунчерах. Поиск (Ctrl K) находит любую игру с трейнером, а кнопка «Добавить игру» позволяет указать .exe игры, установленной отдельно.
answer-missing-game-keywords = не найдена нет в списке добавить exe исполняемый файл найти установленные
answer-hotkeys-title = Хоткеи не работают
answer-hotkeys-body = Хоткеи работают только при запущенном трейнере. Проверьте в разделе «Настройки» → «Хоткеи», что они включены. Режим «В игре» срабатывает только тогда, когда окно игры на переднем плане.
answer-hotkeys-keywords = хоткеи горячие клавиши клавиатура не работают
answer-overlay-title = Оверлей не отображается
answer-overlay-body = В полноэкранном режиме оверлей может не показываться: переключите игру в режим «Окно без рамки». В параметрах игры (⋯) можно переключать режим оверлея между «В игре» и «Поверх игры».
answer-overlay-keywords = оверлей hud не видно не отображается полный экран без рамки

## Wand

wand-store-maps = Карты
wand-store-maps-hint = точки, регионы и значки
wand-store-catalog = Каталог
wand-store-catalog-hint = игры и имя вашего аккаунта
wand-store-trainers = Трейнеры
wand-store-trainers-hint = списки читов
wand-store-trainer-files = Файлы трейнеров
wand-store-trainer-files-hint = DLL трейнеров, скачанные с CDN
wand-store-browser = Браузер
wand-store-browser-hint = кэш WebView2
wand-folder = Папка Wand
wand-folder-hint = ASCEND берёт файлы трейнеров из этой папки
wand-folder-empty = в этой папке нет файлов трейнеров Wand
wand-folder-unset = отсутствуют файлы трейнеров Wand
wand-part-files = Файлы трейнеров
wand-part-files-site = Установите Wand с его сайта и войдите там (рекомендуется)
wand-part-files-about = Файлы Wand для запуска трейнеров, около 70 МБ
wand-part-browser = WebView2 Runtime
wand-part-browser-about = Браузер Microsoft для входа, около 300 МБ
wand-files-unsigned = скачанный файл не подписан WeMod
wand-browser-unfinished = установщик WebView2 не завершил работу
wand-category-challenge = Испытания
wand-category-enemies = Враги
wand-category-game = Игра
wand-category-inventory = Инвентарь
wand-category-physics = Физика
wand-category-player = Игрок
wand-category-stats = Статы
wand-category-teleport = Телепорт
wand-category-vehicles = Транспорт
wand-category-weapons = Оружие
wand-signed-out = ваша сессия Wand завершилась: войдите снова
wand-not-installed = вы не вошли в аккаунт Wand
wand-login-refused = неверная почта, имя пользователя или пароль
wand-login-unchecked = проверка безопасности не пройдена, попробуйте снова
wand-login-unfinished = проверка безопасности не завершена, попробуйте снова
wand-form-google = У аккаунта, созданного через Google, ещё нет пароля: сбросьте его, чтобы задать новый.
wand-form-wine = Или скопируйте %APPDATA%\wemod с ПК на Windows, где выполнен вход в Wand, в ~/.local/share/ascend/Roaming/wemod и запустите приложение снова.
wand-probe-failed = проверка связи с Wand тоже не прошла. Проверьте подключение, настройки VPN или прокси
wand-probe-ok = проверка связи с Wand прошла, но запрос к API не удался по неизвестной причине
wand-proxy-missing = в папке Wand нет GameLauncher.exe, обновите Wand или укажите его текущую папку
wand-proxy-failed = не удалось подготовить игру к запуску без античита
wand-proxy-restart = античит игры запущен: закройте игру и запустите её с трейнером
wand-service-silent = служба Wand не ответила, обновите Wand или укажите его текущую папку
wand-activate-unsupported = этому трейнеру нужен собственный способ загрузки Wand, он пока не поддерживается
wand-trainer-file-missing = файл трейнера не найден (404): откройте игру снова либо запустите трейнер один раз в Wand

## Panel

panel-brand = ASCEND · Пульт
panel-no-game = Игра не открыта
panel-dock-no-run = Не в игре
panel-drawer-close = Закрыть
panel-search-clear = Очистить поиск
panel-link-open = В сети
panel-link-connecting = Подключение
panel-link-lost = Не в сети
panel-connection-title = Подключение
panel-connection-close = Закрыть панель подключения
panel-connection-pairing = Чтобы подключить другое устройство, нажмите значок телефона вверху окна ASCEND. Отсканируйте QR-код устройством, которое хотите подключить.
panel-connection-follows = Язык и цвет акцента — как в ASCEND.
panel-placeholder-refused = Не удалось подключить устройство
panel-placeholder-refused-body = Код уже использовали, срок его действия истёк или было слишком много попыток. Отсканируйте новый QR-код в ASCEND.
panel-placeholder-outdated = Обновите страницу
panel-placeholder-outdated-body = ASCEND обновился, а эта страница устарела.
panel-placeholder-reload = Обновить
panel-placeholder-offline = Нет подключения
panel-placeholder-offline-body = Откройте ASCEND на ПК и нажмите значок телефона вверху окна. Включите «Доступ с телефона» и отсканируйте QR-код. Подключитесь к той же сети, что и ПК.
panel-placeholder-connecting = Подключение к ASCEND
panel-placeholder-pick = Выберите игру
panel-placeholder-pick-body = Откройте библиотеку и выберите игру.
panel-placeholder-browse = Открыть библиотеку
panel-library-title = Библиотека
panel-library-close = Закрыть библиотеку
panel-library-count = { $count ->
    [one] { $count } игра
    [few] { $count } игры
    [many] { $count } игр
   *[other] { $count } игры
}
panel-library-search = Поиск игр
panel-library-playing = Сейчас в игре
panel-library-favorites = Избранное
panel-library-all = Все игры
panel-library-open = Открыта
panel-library-no-match = Нет игр по запросу «{ $query }»
panel-library-empty = Библиотека пуста.
panel-game-start = Запустить игру и трейнер
panel-game-stop = Остановить трейнер
panel-game-favorite = Добавить в избранное
panel-game-unfavorite = Убрать из избранного
panel-run-idle = Трейнер выключен
panel-run-starting = Запуск
panel-run-live = Трейнер работает
panel-run-stopping = Остановка
panel-run-failed = Не удалось запустить
panel-sheet-none = Трейнера пока нет
panel-sheet-none-body = Для этой игры пока нет трейнера. Когда он появится, ASCEND отметит игру в библиотеке.
panel-sheet-pending = Загрузка списка читов
panel-sheet-failed = Не удалось загрузить список читов
panel-sheet-search = Поиск модов
panel-sheet-start-first = Моды станут доступны после запуска игры.
panel-sheet-no-match = Нет модов по запросу «{ $query }»
panel-sheet-matches = { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
}
panel-sheet-end = Всего · { $count ->
    [one] { $count } мод
    [few] { $count } мода
    [many] { $count } модов
   *[other] { $count } мода
}
panel-section-mods = { $count ->
    [one] { $count } мод
    [few] { $count } мода
    [many] { $count } модов
   *[other] { $count } мода
}
panel-section-mods-on = { $count ->
    [one] { $count } мод
    [few] { $count } мода
    [many] { $count } модов
   *[other] { $count } мода
} · { $on }/{ $toggles } вкл.
panel-cheat-pin = Закрепить { $name }
panel-cheat-unpin = Открепить { $name }
panel-actions-reset = Сброс
panel-actions-collect = Коллекция
panel-actions-forget = Удалить коллекцию { $name }
panel-collect-title = Новая коллекция
panel-collect-tip = В коллекцию попадут все включённые моды.
panel-collect-name = Название
panel-collect-cancel = Отмена
panel-collect-save = Сохранить
panel-collect-close = Закрыть
panel-control-press = Применить
panel-control-apply = Применить
panel-control-value = { $name }: значение
panel-control-decrease = Уменьшить { $name }
panel-control-increase = Увеличить { $name }
panel-control-no-options = Нет вариантов
