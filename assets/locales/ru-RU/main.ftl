# Altair App Store — Русская локализация (ru-RU)
#
# Переводчикам:
# 1. Скопируйте эту папку (`assets/locales/en-US/main.ftl`) в `assets/locales/<bcp47>/main.ftl` (например `de-DE`, `es-ES`, `fr-FR`, `ja-JP`, `pt-BR`, `ru-RU`).
# 2. Сохраняйте ключи сообщений слева от `=` и плейсхолдеры вроде `{ $count }` без изменений.
# 3. Отсутствующие ключи автоматически берутся из английского (en-US).

## Navigation & Shell
nav-section-store = Магазин
nav-section-manage = Управление
nav-section-app = Приложение
nav-discover = Обзор
nav-browse = Каталог
nav-packs = Стартовые наборы
nav-library = Библиотека
nav-updates = Обновления
nav-queue = Очередь операций
nav-startup = Автозагрузка
nav-logs = Журнал активности
nav-settings = Настройки
nav-support = Поддержка
nav-about = О программе

## TitleBar & Common Actions
tb-search-placeholder = Поиск приложений, инструментов или ID WinGet…
tb-commands = Команды ({ $shortcut })
tb-sponsor = Спонсировать
tb-star-github = Звезда на GitHub
tb-whats-new = Что нового
tb-check-updates = Проверить обновления
action-get = Получить
action-install = Установить
action-update = Обновить
action-installed = Установлено
action-uninstall = Удалить
action-details = Подробнее
action-launch = Запустить
action-cancel = Отмена
action-retry = Повторить
action-retry-admin = Повторить от имени администратора
action-pin = Закрепить
action-unpin = Открепить
action-ignore = Игнорировать
action-unignore = Не игнорировать
action-refresh = Обновить
action-save = Сохранить
action-clear = Очистить
action-select-all = Выбрать всё
action-select-visible = Выбрать видимые
action-install-selected = Установить выбранное ({ $count })
action-update-selected = Обновить выбранное ({ $count })
action-ignore-selected = Игнорировать выбранное ({ $count })
action-add-to-pack = Сохранить в набор

## Discover & Browse
discover-stats = { $curated } отобранных приложений • { $installed } установлено на ПК
discover-updates-pill = { $count } обновлений готово
browse-title-all = Все приложения
browse-summary = { $matched } подходящих приложений ({ $curated } отобрано • { $total } всего проиндексировано)
browse-rescan = Пересканировать
browse-sync-index = Синхронизировать индекс WinGet

## Updates
updates-all-up-to-date = Все приложения обновлены
updates-available-heading = { $count } обновлений доступно
updates-subtitle = Учитываются закреплённые версии, игнорируемые пакеты, пропущенные версии и самообновляющиеся приложения.
updates-check-now = Проверить сейчас
updates-checking = Проверка…
updates-update-all = Обновить всё ({ $count })

## Settings
settings-title = Настройки
settings-subtitle = Настройте внешний вид, политику обновлений, параметры установки по умолчанию, язык и горячие клавиши.
settings-tab-general = Общие и трей
settings-tab-appearance = Внешний вид
settings-tab-updates = Обновления и защита
settings-tab-packages = Пакеты и хуки
settings-tab-logs = Журналы и очередь
settings-tab-backup = Резервная копия
settings-tab-ignore = Список исключений
settings-tab-shortcuts = Горячие клавиши
settings-language-section = Язык и локализация
settings-language-label = Язык интерфейса
settings-language-auto = Как в системе ({ $resolved })
settings-language-hint = Использует переводы Fluent (.ftl) с автоматическим возвратом к английскому. Поместите свои .ftl-файлы в %LocalAppData%, чтобы посмотреть без пересборки.
settings-language-open-folder = Открыть папку локализаций
settings-language-reload = Перезагрузить переводы


## Библиотека
library-title = Установленная библиотека
library-summary = Показано { $shown } ({ $total } всего обнаружено в Windows)
library-rescan = Обновить список
library-rescanning = Обновление…
library-export-bundle = Экспортировать набор
library-show-all = Показать всё ({ $count })
library-collapse = Свернуть до первых 150
library-cleanup-title = Мастер чистого удаления — { $count } оставшихся папок для { $app } ({ $mb } МБ всего)

## Очередь операций
queue-title = Очередь операций и журнал
queue-subtitle = Операции с пакетами в реальном времени, закреплённый поток терминала и автоочистка элементов очереди.
queue-empty = Очередь пуста. Установите или обновите любое приложение, чтобы следить здесь за ходом выполнения и выводом команд.
queue-clear-completed = Очистить завершённые
queue-copy-diag = Копировать диагностику
queue-terminal-title = ПОТОК ТЕРМИНАЛА (ДЛЯ ПРОДВИНУТЫХ)

## Приложения автозагрузки
startup-title = Приложения автозагрузки Windows
startup-rescan = Пересканировать автозагрузку

## Журналы аудита
logs-title = Журнал активности и история
logs-export = Экспортировать журнал
logs-clear = Очистить историю
logs-empty = Нет событий журнала, соответствующих выбранному фильтру.

## Стартовые наборы, поддержка и история изменений
packs-title = Стартовые наборы и собственные пакеты
packs-subtitle = Создавайте собственные наборы приложений, сохраняйте/делитесь файлами .toml или импортируйте и устанавливайте все приложения одним кликом.
support-title = Помощь, проблемы и предложения
support-subtitle = Нашли ошибку, сбой установщика или есть идея, как улучшить Altair? Откройте структурированный запрос прямо на GitHub — каждый отчёт читается и отслеживается.
changelog-title = Самообновление Altair и история изменений

## Экран «О программе»
about-subtitle = Открытый магазин приложений для Windows, написанный на чистом Rust с GPUI от
about-free-forever = Все основные функции остаются бесплатными навсегда — без платных барьеров и без телеметрии.
about-tile-build = Сборка и среда выполнения
about-tile-license = Лицензия и конфиденциальность
about-tile-catalog = Каталог и безопасность
about-tile-help = Помощь и обратная связь
about-changelog-heading = История версий и что нового
about-libs-heading = Сторонние библиотеки и SDK
about-libs-subtitle = Открытые Rust-крейты, нативные Windows API и инструменты упаковки, на которых работает Altair App Store.
about-expand = Развернуть
about-collapse = Свернуть

## Расширенные настройки и предпочтения
settings-stored-at = Сохранено в { $path }
settings-stored-portable = Сохранено в { $path } (портативный режим)
settings-profile-debug = Профиль: отладочный изолированный
settings-profile-release = Профиль: релизный
settings-help-translate = Помочь с переводом
settings-startup-section = Автозагрузка, трей и уведомления
settings-autostart = Запускать Altair при входе в Windows
settings-startup-mode = Режим запуска
settings-start-window = Запуск в окне
settings-start-tray = Запуск свёрнутым в трей
settings-close-tray = Сворачивать в трей при закрытии окна
settings-tray-dots = Показывать индикаторы статуса на значке в трее
settings-enable-desktop-notifications = Включить уведомления на рабочем столе
settings-enable-inapp-notifications = Включить внутренние уведомления
settings-toast-placement = Расположение уведомлений
settings-toast-duration = Длительность уведомлений
settings-banner-timer = Таймер верхнего баннера
settings-manual-only = Только вручную
settings-startup-registered = Автозагрузка Windows: зарегистрирована
settings-startup-not-registered = Автозагрузка Windows: не зарегистрирована
settings-priv-admin = Права: администратор (UIPI активно)
settings-priv-user = Права: обычный пользователь
settings-relaunch-admin = Перезапустить от имени администратора
settings-test-notification = Тестовое уведомление
settings-hide-tray = Скрыть в трей
settings-quit-altair = Выйти из Altair
settings-storefront-section = Каталог и отображение витрины
settings-show-installed-discover = Показывать установленные приложения в разделе «Обзор»
settings-show-installed-browse = Показывать установленные приложения в разделе «Каталог»
settings-skip-self-updaters = Пропускать самообновляющиеся приложения при проверке обновлений и автообновлениях (Discord, VS Code, Chrome)
settings-check-edge-updates = Проверять обновления Microsoft Edge через WinGet (не рекомендуется для встроенного Edge)
settings-appearance-section = Внешний вид, цвета и анимация
settings-themes-label = Встроенные и собственные темы .toml
settings-import-theme = Импортировать тему .toml
settings-backdrop-label = Фон окна
settings-backdrop-mica = Mica (Win11)
settings-backdrop-acrylic = Acrylic
settings-backdrop-solid = Сплошной
settings-density-label = Плотность карточек
settings-density-compact = Компактная
settings-density-comfortable = Удобная
settings-density-spacious = Просторная
settings-search-width-label = Верхняя строка поиска
settings-font-scale-label = Масштаб шрифта интерфейса
settings-accent-label = Собственный акцент
settings-accent-default = По умолчанию из темы
settings-accent-apply = Применить HEX
settings-reduced-motion = Уменьшенная анимация (отключить эффекты переходов)
settings-os-motion = Учитывать настройку Windows «Эффекты анимации»
settings-sync-win-accent = Синхронизировать основной акцент с персонализацией Windows
settings-fetch-icons = Автоматически загружать и кэшировать реальные значки приложений
settings-fetch-shots = Автоматически загружать и кэшировать скриншоты приложений в окне подробностей
settings-updates-section = Автообновления, планировщик и умные защиты
settings-auto-update-detect = Автоматически обновлять приложения сразу при обнаружении обновлений
settings-update-policy-label = Политика обновлений
settings-policy-manual = Только вручную
settings-policy-notify = Уведомлять меня
settings-policy-silent = Тихое автообновление
settings-check-schedule-label = Расписание проверок
settings-bg-scheduler = Включить фоновые проверки обновлений через Планировщик задач Windows (работает без интерфейса даже при закрытом Altair)
settings-self-update-label = Самообновление Altair
settings-btn-check-altair = Проверить обновление Altair
settings-guard-gaming = Приостанавливать обновления во время игр / полноэкранных приложений
settings-guard-metered = Приостанавливать при лимитированном / точке доступа Wi-Fi
settings-guard-battery = Приостанавливать при режиме энергосбережения (<30%)
settings-guard-quiet = Тихие часы ({ $start }–{ $end })
settings-quiet-window-label = Окно тишины
settings-auto-elevate = Автоматически повышать права для пакетов, требующих администратора (единичное и пакетное UAC)
settings-recheck-now = Перепроверить сейчас
settings-ignored-section = Игнорируемые обновления и пропущенные версии
settings-providers-deps-section = Источники, провайдеры и системные зависимости
settings-providers-deps-subtitle = Включайте или отключайте источники, отслеживайте состояние сканирования в реальном времени, открывайте папки инструментов и устанавливайте или обновляйте WinGet, PowerShell, Scoop, Chocolatey и Git.
settings-btn-rescan-inventory = Пересканировать инвентарь
settings-btn-repair-winget = Восстановить источники WinGet
settings-btn-repairing = Восстановление…
settings-btn-sync-pins = Синхронизировать закрепления WinGet
settings-btn-syncing = Синхронизация…
settings-btn-check-deps = Проверить зависимости
settings-btn-checking = Проверка…
settings-source-github = Прямые релизы GitHub (заметки о выпусках и независимое FOSS)
settings-install-defaults-section = Параметры установки по умолчанию и хранилище
settings-network-catalog-section = Сетевые источники и каталог
settings-hooks-workbench-section = Хуки PowerShell и выполнение
settings-scope-label = Область по умолчанию
settings-scope-user = Пользователь (без UAC, когда возможно)
settings-scope-machine = Компьютер (для всех пользователей)
settings-arch-label = Архитектура
settings-arch-auto = Авто
settings-prefer-scoop = Предпочитать переносимые (Scoop), если доступно
settings-no-desktop-lnk = Не добавлять ярлыки на рабочий стол после установки
settings-no-startmenu-lnk = Не добавлять ярлыки в меню «Пуск» после установки
settings-interactive-installs = Запускать установщики в интерактивном режиме по умолчанию
settings-skip-hash = Пропускать проверку хэша SHA-256 для пользовательских/прямых ресурсов
settings-clean-uninstall = Предлагать проверку оставшихся файлов после удаления
settings-parallel-queue-label = Параллельная очередь
settings-btn-clear-cache = Очистить кэш
settings-cache-limit-label = Лимит кэша
settings-proxy-label = URL HTTP-прокси
settings-btn-apply-proxy = Применить прокси
settings-catalog-url-label = URL ленты каталога
settings-btn-check-catalog = Проверить обновления каталога
settings-prefer-pwsh7 = Предпочитать PowerShell 7 (pwsh.exe) для повышенных runner'ов и хуков
settings-auto-sync-catalog = Авто-синхронизация внешнего удалённого каталога (altair-catalog) при запуске
settings-enable-hooks = Включить хуки PowerShell до/после установки (выполняются при установке и обновлении)
settings-btn-save-hooks = Сохранить хуки установки
settings-queue-section = Терминал очереди операций и автоудаление
settings-always-show-terminal = Всегда показывать область вывода терминала в очереди операций
settings-queue-autoremove-desc = Автоматически удаляет устаревшие карточки задач и вывод потока терминала из очереди операций через выбранный интервал, сохраняя журнал активности нетронутым.
settings-auto-remove-label = Удалять через
settings-removal-scope-label = Область удаления
settings-btn-clear-queue-now = Очистить завершённую очередь сейчас
settings-audit-section = Постоянный журнал активности
settings-audit-summary = Сейчас хранится { $count } событий в { $path } (отслеживает изменения настроек, установки, обновления, удаления, игнорирования, закрепления и ошибки).
settings-btn-open-logs-page = Открыть журнал активности
settings-btn-export-audit = Экспортировать журнал активности
settings-btn-clear-audit = Очистить историю активности
settings-shortcuts-section = Горячие клавиши
settings-shortcuts-hint = Нажмите «Переназначить» и нажмите любую комбинацию клавиш (например, Ctrl+B). Встроенные: Ctrl+1–Ctrl+9, Ctrl+0, Ctrl+L переключают экраны, Esc — назад, F5 — обновить.
settings-shortcut-sidebar = Переключить боковую панель (свернуть / развернуть)
settings-shortcut-refresh = Ручное обновление инвентаря и обновлений
settings-shortcut-palette = Открыть палитру команд
settings-shortcut-search = Фокус на глобальной строке поиска
settings-btn-reset-shortcuts = Сбросить горячие клавиши по умолчанию
settings-cli-section = Headless CLI и руководство по автоматизации
settings-btn-add-path = Добавить в Windows PATH
settings-btn-remove-path = Удалить из PATH
settings-btn-copy = Копировать

logs-subtitle = { $count } записанных событий активности — установки, обновления и хронология настроек (отдельно от терминала очереди и журналов сбоев).
support-activity-logs-title = Журнал активности
support-activity-logs-desc = Постоянная история установок приложений, обновлений, удалений, изменений настроек, закреплений и ошибок (хранится на диске отдельно от живого вывода терминала очереди и диагностических журналов сбоев).
support-activity-logs-open = Открыть журнал активности
about-tile-help-sub = Проблемы, журналы активности и диагностика
settings-btn-open-folder = Открыть папку
settings-audit-retention-label = Автоудаление журналов
support-faq-title = Часто задаваемые вопросы (FAQ)
support-faq-subtitle = Быстрые ответы о SmartScreen, повышении прав UAC, отслеживании релизов GitHub, неуправляемых приложениях и чистом удалении.
about-repos-heading = Связанные репозитории
about-repos-subtitle = Официальный сайт и репозитории каталога сообщества, обеспечивающие работу Altair App Store.
about-repo-website-title = Сайт Altair
about-repo-website-desc = Официальный портал загрузок на Astro, документация CLI и история изменений релизов (altair.gerstudio.com).
about-repo-catalog-title = Каталог сообщества
about-repo-catalog-desc = Отобранные манифесты приложений Windows, стартовые наборы и ночные проверенные по SHA-256 ленты каталога SQLite.
about-repo-open-btn = Открыть репозиторий

browse-sort-popular = Сортировка: популярные
browse-sort-az = Сортировка: А–Я
browse-sort-updated = Сортировка: обновлённые
browse-cat-all = Все
browse-flt-foss = Открытый исходный код
browse-flt-portable = Переносимые
browse-flt-noadmin = Без прав администратора
browse-flt-verified = Проверенные
browse-flt-notelemetry = Без телеметрии
browse-flt-selfupdate = Самообновляющиеся
browse-flt-raw = Все источники (WinGet)
browse-status-default = Статус: по умолчанию
browse-status-not-installed = Статус: не установлено
browse-status-installed = Статус: установлено
browse-src-curated = Источник: лучшее совпадение
browse-src-all = Источник: все
browse-reset-filters = Сбросить фильтры
browse-select-visible = Выбрать видимые

## Источники пакетов, глобальные инструменты разработчика и GitHub PAT
settings-sources-section = Включённые источники пакетов и авторизация GitHub
settings-sources-subtitle = Переключайте активные настольные провайдеры и глобальные цепочки инструментов разработчика и просматривайте состояние сканирования в реальном времени.
settings-dev-tools-heading = Глобальные провайдеры инструментов разработчика
settings-dev-tools-scope-note = Только глобальная область — Altair никогда не читает и не изменяет локальные virtualenv, node_modules или .config/dotnet-tools.json. По умолчанию без повышенных прав.
settings-github-pat-heading = Аутентификация GitHub API (необязательно, рекомендуется)
settings-github-pat-info = Неаутентифицированные проверки релизов GitHub используют 60 запросов/час на IP. Добавление токена доступа только для чтения публичных репозиториев (необязательно, настоятельно рекомендуется — не требуются права записи, хранится зашифрованным в Диспетчере учётных данных Windows) повышает квоту до 5 000 запросов/час.


## Пустые состояния и контекстные подсказки
empty-filtered-title = Ничего не соответствует этим фильтрам.
empty-clear-filters-cta = Очистить фильтры
empty-clear-search-cta = Очистить поиск
empty-provider-unavailable-title = Этот источник сейчас недоступен.
empty-offline-title = Вы не в сети.
empty-offline-desc = Вы не в сети. Мы переподключимся, когда сеть снова появится.
empty-scan-failed-title = Не удалось завершить сканирование.
empty-scan-failed-desc = Один или несколько включённых источников пакетов не удалось отсканировать. Раскройте состояние источников пакетов выше или повторите попытку, прежде чем считать, что всё обновлено.
empty-scan-failed-cta = Повторить сканирование

loading-initial-title = Подготовка…
loading-initial-desc = Подготавливаем ваши приложения и информацию о пакетах.
loading-sources-title = Проверка ваших источников ПО
loading-sources-desc = Поиск доступных обновлений среди включённых провайдеров.
loading-catalog-title = Обновление каталога
loading-catalog-desc = Обновление информации о приложениях и поисковых индексов.
loading-startup-desc = Сканирование реестра Windows, папок автозагрузки, запланированных задач и упакованных приложений.

empty-queue-status = ОЧЕРЕДЬ ПРОСТАИВАЕТ
empty-queue-idle-title = Всё спокойно на фронте установок.
empty-queue-idle-desc = Сейчас нет активных задач. Когда вы установите или обновите приложение, здесь появится ход выполнения и вывод команд.
empty-queue-idle-cta = Изучить приложения
empty-queue-filtered-title = Нет задач, соответствующих этому виду.
empty-queue-filtered-desc = Нет задач в очереди или завершённых, соответствующих активному фильтру статуса.
empty-queue-filtered-cta = Показать все задачи

empty-updates-clean-title = Вы в курсе всех обновлений.
empty-updates-clean-desc = Ваши установленные приложения в хорошем состоянии. Мы сообщим, когда появятся обновления.
empty-updates-clean-cta = Проверить обновления
empty-updates-filtered-desc = Очистите активный фильтр провайдера или экосистемы, чтобы увидеть все доступные обновления.
empty-updates-filtered-cta = Показать всех провайдеров
empty-updates-queued-title = Все ожидающие обновления находятся в очереди операций
empty-updates-queued-desc = Ход активных загрузок и установок показан в очереди операций.
empty-updates-queued-cta = Открыть очередь операций
empty-updates-suppressed-title = Сейчас нет применимых обновлений
empty-updates-suppressed-desc = { $count } исключённых приложений или пропущенных версий скрыты из этого списка.
empty-updates-suppressed-cta = Управление исключениями ({ $count })

empty-library-title = Ваша коллекция начинается здесь.
empty-library-desc = Установленные приложения появятся здесь, как только Altair просканирует вашу систему.
empty-library-cta = Сканировать установленные приложения
empty-library-filtered-desc = Попробуйте сбросить активные фильтры библиотеки или изменить поисковый запрос.
empty-duplicates-title = Дубликаты установок не найдены.
empty-duplicates-filtered-desc = Группы дубликатов не соответствуют вашему текущему фильтру поиска.
empty-duplicates-desc = Параллельные среды выполнения (VC++ Redistributable, .NET SDK, Python) и каналы Insiders/Canary исключаются автоматически во избежание ложных срабатываний.

empty-discover-title = Отличное ПО уже близко.
empty-discover-desc = Изучайте полезные приложения, открывайте новые инструменты и создавайте свой идеальный набор.
empty-discover-cta = Просмотреть приложения

empty-browse-title = Нет результатов по этому запросу.
empty-browse-desc = Попробуйте другое имя, ID пакета или поисковый термин. Также можно сбросить часть фильтров.
empty-browse-filtered-desc = Ни одно приложение не соответствует активным фильтрам категорий или атрибутов.

empty-startup-title = Спокойный запуск Windows.
empty-startup-desc = В этой системе не обнаружено записей автозагрузки.
empty-startup-filtered-desc = Не найдено записей автозагрузки, соответствующих этому виду.
empty-startup-cta = Пересканировать автозагрузку

empty-ignore-overview-title = Приложений не осталось.
empty-ignore-overview-desc = Приложения и пропущенные версии, которые вы исключаете из обновлений, появятся здесь.
empty-ignore-apps-title = Сейчас ни одно приложение не игнорируется.
empty-ignore-apps-filtered-title = Ни одно игнорируемое приложение не соответствует поиску.
empty-ignore-apps-desc = Откройте меню с многоточием (…) в любой строке библиотеки или обновлений и выберите «Игнорировать обновления», чтобы скрыть все будущие обновления для этого приложения.
empty-ignore-skipped-title = Нет пропущенных версий.
empty-ignore-skipped-filtered-title = Ни одна пропущенная версия не соответствует поиску.
empty-ignore-skipped-desc = В обновлениях откройте меню с многоточием (…) любого ожидающего обновления и выберите «Пропустить эту версию», чтобы отложить конкретный выпуск.
empty-ignore-search-desc = Очистите или измените верхнее поле поиска, чтобы увидеть все исключённые записи.

empty-logs-title = Пока нечего сообщить.
empty-logs-desc = Установки, обновления, удаления и изменения настроек появятся здесь после записи.
empty-logs-filtered-desc = Нет записанных событий журнала активности, соответствующих активному фильтру категории или поиска.

empty-backup-title = Ожидает создания ваша первая резервная копия.
empty-backup-desc = Сохраняйте локальный снимок .toml или .ubundle ваших установленных приложений и настроек в любой момент.
empty-backup-cta = Создать резервную копию

# --- Appearance tab hints & labels (extracted from views/settings/appearance.rs) ---
settings-import-theme-hint = Импорт пользовательской цветовой темы .toml в Altair
settings-theme-chip-hint = Применить этот вариант темы
settings-backdrop-chip-hint = Переключить стиль прозрачности поверхности окна
settings-density-chip-hint = Настроить отступы карточек и строк в разделах «Каталог» и «Библиотека»
settings-search-width-chip-hint = Выберите компактный, удобный или полноразмерный размер строки поиска сверху
settings-sbw-compact = Компактный (360px)
settings-sbw-comfortable = Удобный (520px)
settings-sbw-fullwidth = Полная ширина
settings-font-scale-chip-hint = Масштабировать размер текста интерфейса в Altair
settings-accent-default-hint = Использовать встроенный основной акцентный цвет активной темы
settings-accent-color-hint = Установить цвет акцента: { $name } ({ $hex })
settings-accent-color-indigo = Индиго
settings-accent-color-sky = Небесный
settings-accent-color-cyan = Циан
settings-accent-color-emerald = Изумрудный
settings-accent-color-amber = Янтарный
settings-accent-color-rose = Розовый
settings-accent-color-violet = Фиолетовый
settings-accent-color-pink = Малиновый
settings-accent-apply-hint = Применить пользовательский акцентный цвет #RRGGBB с автоконтрастом
settings-reduced-motion-hint = Отключить анимации появления экрана и оверлеев
settings-os-motion-hint = Автоматически учитывать настройки анимаций доступности Windows
settings-win-accent-tooltip = Считывать цвет акцента DWM Windows и применять его к кнопкам и выделениям
settings-sync-win-accent-desc = Согласовать основные акцентные выделения с цветом персонализации Windows
settings-fetch-icons-hint = Локально скачивать отобранные PNG-иконки приложений для быстрой отрисовки
settings-fetch-shots-hint = Лениво кэшировать превью с GitHub и сайтов при открытии карточки приложения

# --- General tab hints & labels (extracted from views/settings/general.rs) ---
settings-language-dropdown-hint = Выбрать язык интерфейса Altair
settings-language-open-folder-hint = Открыть локальную папку .ftl для проверки пользовательских переводов без пересборки
settings-language-reload-hint = Повторно сканировать встроенные и локальные файлы переводов .ftl
settings-language-contribute = Хотите помочь перевести Altair на свой язык или уточнить перевод? Будем рады вашему вкладу на GitHub!
settings-help-translate-hint = Открыть руководство по отправке переводов на GitHub
settings-autostart-hint = Зарегистрировать запись запуска при входе в Windows для текущего профиля
settings-start-window-hint = Открывать главное окно сразу при запуске
settings-start-tray-hint = Запускать молча в системном трее до нажатия
settings-close-tray-hint = Продолжать работу Altair в фоновом трее при закрытии окна
settings-tray-dots-hint = Рисовать цветные кружки-индикаторы на значке трея для обновлений, установок, пауз и ошибок
settings-desktop-notifications-hint = Показывать нативные уведомления Windows, когда Altair свёрнут, в трее или выполняет фоновые проверки
settings-desktop-notifications-on = Системные уведомления включены.
settings-desktop-notifications-off = Системные уведомления отключены.
settings-inapp-notifications-hint = Показывать всплывающие подтверждения и прогресс внутри окна Altair
settings-inapp-notifications-on = Внутренние уведомления включены.
settings-inapp-notifications-off = Внутренние уведомления отключены.
settings-toast-placement-hint = Угол привязки для всплывающих уведомлений
settings-toast-placement-top-right = Справа сверху
settings-toast-placement-top-left = Слева сверху
settings-toast-placement-top-center = По центру сверху
settings-toast-placement-bottom-right = Справа снизу
settings-toast-placement-bottom-left = Слева снизу
settings-toast-placement-bottom-center = По центру снизу
settings-toast-duration-hint = Задержка автоскрытия всплывающих уведомлений
settings-banner-timer-hint = Таймер автоскрытия верхней панели со визуальным отсчётом
settings-banner-timer-set = Таймер верхней панели установлен: { $value }.
settings-uipi-warning = Windows UIPI может блокировать снимки экрана и глобальные горячие клавиши, пока в фокусе окно с повышенными правами. Рекомендуется обычный режим.
settings-relaunch-admin-hint = Перезапустить Altair с полными правами администратора Windows
settings-test-notification-hint = Проверить и верхнюю панель с отсчётом, и всплывающее уведомление
settings-preview-banner = Тестовая панель — наведите, чтобы приостановить отсчёт!
settings-hide-tray-hint = Аккуратно скрыть главное окно в системный трей Windows
settings-quit-altair-hint = Полностью завершить Altair (включая системный трей)
settings-show-installed-discover-hint = Показывать уже установленные приложения в лентах витрины «Обзор»
settings-show-installed-browse-hint = Показывать уже установленные приложения в категориях и сетках поиска раздела «Каталог»
