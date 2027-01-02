<p align="center">
  <img src="assets/icon.png" alt="STORM LIMITS" width="128" height="128"/>
</p>

<h1 align="center">STORM LIMITS</h1>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-Native-8b5cf6?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/>
  <img src="https://img.shields.io/badge/WebView2-Edge-06b6d4?style=for-the-badge" alt="WebView2"/>
  <img src="https://img.shields.io/badge/Tokio-Async-3b82f6?style=for-the-badge" alt="Tokio"/>
  <img src="https://img.shields.io/badge/Windows-DPAPI-10b981?style=for-the-badge" alt="Windows DPAPI"/>
  <img src="https://img.shields.io/badge/2FA-TOTP_RFC_6238-f59e0b?style=for-the-badge" alt="TOTP 2FA"/>
  <img src="https://img.shields.io/badge/WhenReset-Radar-fb7185?style=for-the-badge" alt="WhenReset Radar"/>
  <img src="https://img.shields.io/badge/Languages-16-ec4899?style=for-the-badge" alt="16 Languages"/>
</p>

## Описание

**STORM LIMITS** - компактное, быстрое и оптимизированное настольное приложение на Rust для Windows в единой дизайн-системе **STORM PRISM**. Программа отслеживает 5-часовые и недельные сбросы лимитов Google Gemini и моделей Claude/3P в **Antigravity** сразу по множеству подключенных аккаунтов Google, выводит ближайший сброс на главной панели, интегрирует глобальный радар сбросов `whenreset.dev` и объединяет зашифрованное хранилище учетных данных (`Windows DPAPI`) со встроенным генератором 2FA-кодов (`TOTP`), резервным E-mail, напоминаниями о смене пароля и контролем сроков действия аккаунтов.

<details>
<summary><strong>Скриншоты интерфейса</strong></summary>

<p align="center">
  <img src="assets/screenshots/01_main.png" alt="Главная панель STORM LIMITS" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/02_vault.png" alt="Хранилище данных, 2FA и напоминаний" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/03_settings.png" alt="Настройки STORM LIMITS" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/04_accounts.png" alt="Все подключенные аккаунты и сортировка" width="900"/>
</p>
<p align="center">
  <img src="assets/screenshots/05_guide.png" alt="Интерактивная визуальная инструкция STORM LIMITS" width="900"/>
</p>

</details>

## Происхождение и форки

STORM LIMITS является полностью оригинальной разработкой **STORM TEAM**, созданной с нуля на Rust с нативной оболочкой Windows (`tao` + `wry` WebView2). Архитектура интерфейса, темы, акценты, шрифты, системный трей, автообновление и единый установщик полностью соответствуют стандартам экосистемы **STORM** (наряду с **STORM KEYS**, **STORM READER** и **STORM TORRENT**).

## Описание технологического стека

- **Нативное ядро на Rust**: многопоточный рантайм `tokio`, HTTP-клиент `reqwest` (`rustls-tls`), локальный OAuth 2.0 + PKCE сервер обратной петли (`127.0.0.1:0`), встроенный RFC 6238 SHA-1 TOTP генератор и парсер `otpauth://`, XML/JSON-клиент `whenreset.dev`.
- **Отказоустойчивое хранилище**: шифрование токенов обновления, паролей и секретов 2FA через системный **Windows DPAPI** (`CryptProtectData` / `CryptUnprotectData`), атомарная запись через `FlushFileBuffers` + `MoveFileExW` (`MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH`), автоматические ротируемые резервные копии (`accounts.json.bak`, `accounts.json.bak2`, `settings.json.bak`), карантин поврежденных файлов и автовосстановление при сбоях питания.
- **Оболочка Windows**: `tao` и `wry` (WebView2 с изоляцией кэша в `%LOCALAPPDATA%\STORM LIMITS\WebView2`), безрамочный заголовок с кнопкой сворачивания сайдбара, единая 28-пиксельная нижняя строка состояния, чистые заголовки на панели задач и Alt+Tab, системный трей с кастомным темным меню без белых рамок и поддержка компактного режима поверх всех окон.
- **Интерфейс**: 100% офлайн HTML/CSS/JS без внешних CDN-шрифтов в едином дизайне **STORM PRISM**: 13 тем оформления (`STORM MIDNIGHT` по умолчанию), 13 акцентных цветов, 11 шрифтов (`Century Gothic` по умолчанию), 5 структур навигации с режимом «Только иконки», 10 четких наборов иконок (по умолчанию sculpted_toy_hd), 4 вида макета, Умный поиск (`Ctrl+K`), масштабирование, чистый контраст (`#000000` / `#ffffff`), мягкое 12% выделение, радиусы контролов `<= 6px` и панелей `<= 8px`, изолированные карточки переключателей, ограниченно управляемая ширина левого сайдбара (224-420px, Закон 75), сквозной Drag-and-Drop JSON-резервных копий (Закон 71), изменяемое по размеру окно настроек с вкладками (`Оформление`, `Система`, `Резервная копия`, `О программе`), встроенная инструкция (`F1`), адаптивность без горизонтальной прокрутки (390px..4K), поддержка RTL (`ar`/`ur`) и 16 языков в алфавитном порядке на родном языке.
- **Автообновление и установщик**: тихая проверка обновлений при запуске через два зеркала (**STORM GAMES WORLD** и **GitHub**), проверка HTTPS-доменов, SHA-256 и цифровой подписи Authenticode, плюс единый темный установщик **STORM INSTALLER** на .NET Windows Forms (стандартный и портативный режимы, тихая установка `/S` и безопасное удаление).

## Ключевые возможности

- **Мониторинг квот Antigravity по множеству аккаунтов**: подключение неограниченного числа аккаунтов Google через OAuth 2.0 (PKCE) или ручные таймеры, переключение одним кликом, автоматический вывод ближайшего активного сброса на главной панели.
- **Точная модель 5-часового и недельного лимитов**: отображение реальных квот с учетом соотношения `1%` недельного лимита к `10%` 5-часового окна, автоматическая блокировка 5-часового окна при исчерпании недельного (`0%`), индикатор темпа расхода недели, отдельный пул Claude/3P и объединенные карточки моделей (`Gemini 4 Hydrogen`, `Gemini 4 Neon`, `Gemini 4 Carbon`, `Nano Banana 3`, `Claude Opus 5.5`, `Claude Sonnet 5.5`).
- **Сортировка подключенных аккаунтов**: быстрая сортировка списка аккаунтов по порядку добавления, остатку 5-часового (`5ч`) или 7-дневного (`7д`) лимита с переключением направления (`↓`/`↑`) в сайдбаре, быстрой ленте и вкладке `Аккаунты`.
- **Зашифрованное хранилище, 2FA и напоминания**: хранение логина, **резервного E-mail**, скрытого пароля (`Windows DPAPI`), **даты напоминания о смене пароля** (`+14/+30/+60/+90 д`), ключа 2FA с живым 6-значным кодом (обновление каждые 30 секунд и умное копирование), даты окончания действия аккаунта с подсветкой ближайших сроков, **комментариев** и **ручного выбора тарифа** (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`).
- **Глобальные сбросы WhenReset**: интеграция с `whenreset.dev` (JSON API + RSS-фолбэк), статистика за 30 дней, средний интервал, ожидаемое окно и оповещения о внеплановых глобальных сбросах.
- **Единые настройки оформления STORM PRISM с живым предпросмотром**: 13 канонических тем (`STORM MIDNIGHT`, `STORM DAY`, `STORM NIGHT`, `STORM DREAM`, `STORM ELEMENTS`, `STORM GOTHIC`, `STORM ENERGY`, `STORM BLADE`, `STORM ELECTRO`, `STORM FANTASY`, `STORM CYBERPUNK 2077`, `STORM WARHAMMER 40K`, `STORM CITY`), 13 акцентов, 11 шрифтов (`Century Gothic` по умолчанию), 5 структур навигации + режим «Только иконки», 10 четких наборов иконок (по умолчанию sculpted_toy_hd), 4 вида макета, Умный поиск `Ctrl+K`, дедуплицированное меню и панели, многоцветные векторные SVG-иконки (`--ico-*`, Закон 61), мгновенная синхронизация профиля экосистемы (`%AppData%\STORM\ecosystem_profile.json`) строго по явному выбору пользователя (с защитой от фоновых перезаписей), лента статуса квот без секретов (`%AppData%\STORM\limits_status.json`), чистый центр запуска приложений **Экосистемы STORM** с уникальными иконками, глубокие ссылки `storm://limits/...`, поиск и фильтры аккаунтов, умная рекомендация приоритетного аккаунта (чтобы не сгорели срок и квота или быстрее запустился отсчёт сброса) и уведомления при восстановлении лимита до 100%.
- **Системный трей и компактный режим**: сворачивание в трей при закрытии (отключается в `Настройки -> Система` с окном подтверждения выхода), тематическое контекстное меню трея, ближайший сброс при наведении в трее и компактный виджет поверх всех окон.
- **Безопасность и приватность**: ноль телеметрии, ноль сторонних CDN, локальное шифрование секретов через Windows DPAPI, проверка SHA-256 и цифровой подписи Authenticode для обновлений.

## Поддерживаемые платформы и форматы

- **Операционная система**: Windows 10 / Windows 11 (64-bit, Microsoft Edge WebView2 Runtime).
- **Форматы поставки**: подписанный установщик `Setup.exe` и портативный архив `Portable.zip`.
- **Локализация интерфейса, инструкции, установщика и документации**: 16 языков в алфавитном порядке на родном языке (автоопределение языка ОС, полная поддержка RTL для арабского и урду).

## Установка и запуск

- **Стандартная установка**: скачайте файл `Setup.exe` со страницы релизов GitHub или STORM GAMES WORLD и запустите мастер установки. Путь по умолчанию: `C:\Program Files\STORM LIMITS`. Тихая установка поддерживается флагом `/S`.
- **Портативный режим**: скачайте архив `Portable.zip`, распакуйте в любую папку и запустите `STORM LIMITS.exe`. Все данные и кэш WebView2 хранятся локально в папке `data/` рядом с маркером `.portable`, без записей в реестр.
- **Сворачивание в трей**: включено по умолчанию и настраивается в `Настройки -> Система`.

## Благодарности

- **Сервисы и данные**: `whenreset.dev` - открытая статистика и история глобальных сбросов квот Antigravity Gemini.
- **Стандарты и криптография**: RFC 6238 (TOTP), OAuth 2.0 + PKCE и Windows DPAPI / WinVerifyTrust.
- **Технологии и библиотеки**: Rust, `tao`, `wry`, `tokio`, `reqwest`, `serde`, `chrono`, `sha2`, `base64`, `quick-xml`, `windows-sys`, .NET Windows Forms и WebView2.
- **Дизайн-система и экосистема**: **STORM CONNECT**, **STORM KEYS**, **STORM READER**, **STORM TORRENT**, **STORM ARCHIVATOR** и единая система оформления **STORM PRISM** от **STORM TEAM**.

## Локализация и описание на 16 языках

<details>
<summary>Deutsch</summary>

<div>

**Kompakter Rust-Monitor für Google Gemini 5-Stunden- und Wochenlimits in Antigravity**

- Multi-Account Google OAuth 2.0 (PKCE) mit lokaler Windows-DPAPI-Verschlüsselung und automatischen Backups (`.bak` / `.bak2`)
- Präzise 5-Stunden- und Wochen-Countdown-Anzeigen, Sortierung nach `5h` und `7T`, Modell-Indikatoren und globaler WhenReset-Radar (`whenreset.dev/gemini`)
- Integrierter Tresor pro Konto: Login, Wiederherstellungs-E-Mail, Passwort mit Wechsel-Erinnerung, RFC-6238-TOTP-2FA-Generator (30 Sek.), Ablaufdatum, Kommentar und Tarifauswahl (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 Themen, 13 Akzente, 11 Schriftarten, 5 Navigationsstrukturen, 5 Icon-Pakete, 4 Ansichten, `Ctrl+K` Smart-Suche, 16 Sprachen (inkl. RTL), System-Tray, Kompaktmodus und stille automatische Updates

Starten Sie `Setup.exe` für die Standardinstallation in `C:\Program Files\STORM LIMITS` oder entpacken Sie `Portable.zip` und starten Sie `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>English</summary>

<div>

**Compact Rust desktop monitor for Google Gemini 5-hour and weekly quota resets in Antigravity**

- Multi-account Google OAuth 2.0 (PKCE) with Windows DPAPI encryption and crash-safe atomic rolling backups (`.bak` / `.bak2`)
- Accurate 5-hour and weekly quota gauges, `5h` / `7d` account sorting, merged Antigravity model indicators, and global `whenreset.dev/gemini` reset radar
- Per-account encrypted vault: login, recovery e-mail, password with change reminder date, RFC 6238 TOTP 2FA live code generator (30s), account expiration tracking, comments, and tier selection (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 themes, 13 accents, 11 fonts, 5 navigation structures, 10 crisp icon packs (default sculpted_toy_hd), 4 layout views, `Ctrl+K` smart search, 16 languages (with RTL), themed system tray, compact always-on-top mode, and dual-mirror silent auto-updates

Run `Setup.exe` for standard installation into `C:\Program Files\STORM LIMITS` or extract `Portable.zip` and launch `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Español</summary>

<div>

**Monitor de escritorio en Rust para los reinicios de cuotas de 5 horas y semanales de Google Gemini en Antigravity**

- Múltiples cuentas Google OAuth 2.0 (PKCE) con cifrado local Windows DPAPI y copias de seguridad automáticas (`.bak` / `.bak2`)
- Indicadores de 5 horas y semanales, ordenación por límites `5h` y `7d`, tarjetas de modelos y radar global `whenreset.dev/gemini`
- Bóveda por cuenta: usuario, e-mail de recuperación, contraseña con recordatorio de cambio, generador 2FA TOTP (30 s), fecha de expiración, comentarios y selección de plan (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 temas, 13 acentos, 11 fuentes, 5 estructuras de navegación, 5 paquetes de iconos, 4 vistas, búsqueda inteligente `Ctrl+K`, 16 idiomas (con RTL), bandeja del sistema, modo compacto y actualizaciones automáticas

Ejecute `Setup.exe` para instalar en `C:\Program Files\STORM LIMITS` o descomprima `Portable.zip` y ejecute `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Français</summary>

<div>

**Moniteur de bureau en Rust pour suivre les réinitialisations 5 heures et hebdomadaires de Google Gemini dans Antigravity**

- Multi-comptes Google OAuth 2.0 (PKCE) avec chiffrement Windows DPAPI et sauvegardes automatiques (`.bak` / `.bak2`)
- Jauges 5 heures et hebdomadaires, tri des comptes par `5h` et `7j`, indicateurs par modèle et radar global `whenreset.dev/gemini`
- Coffre-fort par compte : identifiant, e-mail de récupération, mot de passe avec rappel de changement, générateur 2FA TOTP (30 s), date d'expiration, commentaires et sélection d'offre (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM : 13 thèmes, 13 accents, 11 polices, 5 structures de navigation, 5 packs d'icônes, 4 vues, recherche intelligente `Ctrl+K`, 16 langues (avec RTL), zone de notification thématique, mode compact et mises à jour automatiques

Lancez `Setup.exe` pour installer dans `C:\Program Files\STORM LIMITS` ou extrayez `Portable.zip` et exécutez `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Italiano</summary>

<div>

**Monitor desktop in Rust per i reset delle quote di 5 ore e settimanali di Google Gemini in Antigravity**

- Multi-account Google OAuth 2.0 (PKCE) con crittografia locale Windows DPAPI e backup automatici (`.bak` / `.bak2`)
- Indicatori 5 ore e settimanali, ordinamento per `5h` e `7g`, stato modelli e radar globale `whenreset.dev/gemini`
- Cassaforte per account: login, e-mail di recupero, password con promemoria di cambio, generatore 2FA TOTP (30 s), data di scadenza, commenti e selezione del piano (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 temi, 13 colori di accento, 11 caratteri, 5 strutture di navigazione, 5 pacchetti di icone, 4 viste, ricerca intelligente `Ctrl+K`, 16 lingue (con RTL), tray di sistema, modalità compatta e aggiornamenti automatici

Avvia `Setup.exe` per installare in `C:\Program Files\STORM LIMITS` oppure estrai `Portable.zip` e avvia `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Português (Brasil)</summary>

<div>

**Monitor desktop em Rust para acompanhar resets de 5 horas e semanais do Google Gemini no Antigravity**

- Múltiplas contas Google OAuth 2.0 (PKCE) com criptografia Windows DPAPI e backups automáticos (`.bak` / `.bak2`)
- Medidores de 5 horas e semanais, ordenação por `5h` e `7d`, cartões de modelos e radar global `whenreset.dev/gemini`
- Cofre por conta: login, e-mail de recuperação, senha com lembrete de troca, gerador 2FA TOTP (30 s), data de expiração, comentários e seleção de plano (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 temas, 13 cores de destaque, 11 fontes, 5 estruturas de navegação, 5 pacotes de ícones, 4 visualizações, busca inteligente `Ctrl+K`, 16 idiomas (com RTL), bandeja do sistema, modo compacto e atualizações automáticas

Execute `Setup.exe` para instalar em `C:\Program Files\STORM LIMITS` ou extraia `Portable.zip` e abra `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Tiếng Việt</summary>

<div>

**Ứng dụng Rust gọn nhẹ theo dõi chu kỳ đặt lại giới hạn 5 giờ và hàng tuần của Google Gemini trong Antigravity**

- Hỗ trợ nhiều tài khoản Google OAuth 2.0 (PKCE) mã hóa Windows DPAPI với sao lưu tự động (`.bak` / `.bak2`)
- Đồng hồ 5 giờ và hàng tuần, sắp xếp theo giới hạn `5h` và `7d`, chỉ báo từng mô hình và radar `whenreset.dev/gemini`
- Kho lưu trữ theo tài khoản: đăng nhập, e-mail khôi phục, mật khẩu kèm nhắc đổi mật khẩu, mã 2FA TOTP (30 giây), ngày hết hạn, ghi chú và chọn gói (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 chủ đề, 13 màu nhấn, 11 phông chữ, 5 cấu trúc điều hướng, 5 bộ biểu tượng, 4 chế độ xem, tìm kiếm thông minh `Ctrl+K`, 16 ngôn ngữ (hỗ trợ RTL), khay hệ thống, chế độ gọn và cập nhật tự động

Chạy `Setup.exe` để cài đặt vào `C:\Program Files\STORM LIMITS` hoặc giải nén `Portable.zip` và chạy `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Беларуская</summary>

<div>

**Кампактны манітор на Rust для адсочвання 5-гадзінных і тыднёвых скідаў лімітаў Google Gemini у Antigravity**

- Падтрымка некалькіх акаўнтаў Google OAuth 2.0 (PKCE) з шыфраваннем Windows DPAPI і аўтаматычнымі рэзервовымі копіямі (`.bak` / `.bak2`)
- Дакладныя індыкатары 5г і 7д, сартаванне па лімітах, карткі мадэляў і глабальны радар `whenreset.dev/gemini`
- Сховішча даных акаўнта: лагін, рэзервовы E-mail, пароль з напамінам пра змену, генератар 2FA TOTP (30 с), тэрмін дзеяння, каментарый і выбар тарыфу (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 тэм, 13 акцэнтаў, 11 шрыфтоў, 5 структур навігацыі, 10 набораў іконак (sculpted_toy_hd), 4 віды макета, разумны пошук `Ctrl+K`, 16 моў (укл. RTL), сістэмны трэй, кампактны рэжым і аўтаабнаўленне

Запусціце `Setup.exe` для ўстаноўкі ў `C:\Program Files\STORM LIMITS` або распакуйце `Portable.zip` і запусціце `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Русский</summary>

<div>

**Компактный трекер 5-часовых и недельных сбросов лимитов Google Gemini в Antigravity на Rust**

- Мультиаккаунт Google OAuth 2.0 (PKCE) с шифрованием Windows DPAPI и отказоустойчивыми резервными копиями (`.bak` / `.bak2`)
- Точные 5-часовые и недельные индикаторы, сортировка аккаунтов по `5ч` и `7д`, карточки моделей и глобальный радар `whenreset.dev/ru/gemini`
- Хранилище для каждого аккаунта: логин, резервный E-mail, пароль с напоминанием о смене, генератор 2FA TOTP (30 с), срок действия, комментарий и выбор тарифа (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 тем, 13 акцентов, 11 шрифтов, 5 структур навигации, 10 четких наборов иконок (по умолчанию sculpted_toy_hd), 4 вида макета, Умный поиск `Ctrl+K`, 16 языков (включая RTL), системный трей, компактный режим и тихое автообновление

Запустите `Setup.exe` для установки в `C:\Program Files\STORM LIMITS` или распакуйте `Portable.zip` и запустите `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>Українська</summary>

<div>

**Компактний трекер 5-годинних і тижневих скидань лімітів Google Gemini в Antigravity на Rust**

- Мультиакаунт Google OAuth 2.0 (PKCE) із шифруванням Windows DPAPI та автоматичними резервними копіями (`.bak` / `.bak2`)
- Точні індикатори 5г і 7д, сортування акаунтів за лімітами, картки моделей і глобальний радар `whenreset.dev/gemini`
- Сховище даних кожного акаунта: логін, резервний E-mail, пароль із нагадуванням про зміну, генератор 2FA TOTP (30 с), термін дії, коментар і вибір тарифу (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 тем, 13 акцентів, 11 шрифтів, 5 структур навігації, 10 наборів іконок (sculpted_toy_hd), 4 види макета, розумний пошук `Ctrl+K`, 16 мов (вкл. RTL), системний трей, компактний режим і тихе автооновлення

Запустіть `Setup.exe` для встановлення в `C:\Program Files\STORM LIMITS` або розпакуйте `Portable.zip` і запустіть `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>اردو</summary>

<div dir="rtl">

**Antigravity میں Google Gemini کی 5 گھنٹے اور ہفتہ وار حدود کے لیے Rust ڈیسک ٹاپ مانیٹر**

- Windows DPAPI انکرپشن اور خودکار بیک اپس (`.bak` / `.bak2`) کے ساتھ متعدد Google OAuth 2.0 اکاؤنٹس
- 5 گھنٹے اور ہفتہ وار ٹائمرز، `5h` اور `7d` کے مطابق ترتیب، ماڈلز کے کارڈز اور `whenreset.dev/gemini` عالمی ریڈار
- ہر اکاؤنٹ کے لیے محفوظ والٹ: لاگ ان، بیک اپ ای میل، پاس ورڈ تبدیلی کی یاد دہانی، 2FA TOTP کوڈ جنریٹر (30 سیکنڈ), میعاد، تبصرہ اور پلان کا انتخاب (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 تھیمز، 13 رنگ، 11 فونٹس، 5 نیویگیشن ڈھانچے، 5 آئیکن پیک، 4 لے آؤٹ، `Ctrl+K` اسمارٹ تلاش، 16 زبانیں (RTL سمیت)، سسٹم ٹرے، کمپیکٹ موڈ اور خودکار اپ ڈیٹس

معیاری انسٹالیشن کے لیے `Setup.exe` چلائیں یا `Portable.zip` نکال کر `STORM LIMITS.exe` کھولیں۔

</div>

</details>

<details>
<summary>العربية</summary>

<div dir="rtl">

**متتبع سطح مكتب بلغة Rust لإعادة تعيين حدود 5 ساعات والحدود الأسبوعية لـ Google Gemini في Antigravity**

- دعم متعدد الحسابات عبر Google OAuth 2.0 (PKCE) مع تشفير Windows DPAPI ونسخ احتياطية تلقائية (`.bak` / `.bak2`)
- مؤشرات دقيقة لـ 5 ساعات وأسبوعية، فرز الحسابات حسب `5h` و `7d`، بطاقات النماذج ورادار `whenreset.dev/gemini`
- خزنة مشفرة لكل حساب: تسجيل الدخول، البريد الاحتياطي، كلمة المرور مع تذكير التغيير، مولد رموز 2FA TOTP (كل 30 ثانية) وتاريخ الانتهاء والتعليق واختيار الخطة (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 سمة، 13 لونا مميزا، 11 خطا، 5 هياكل تنقل، 5 حزم أيقونات، 4 طرق عرض، البحث الذكي `Ctrl+K`، 16 لغة (مع دعم RTL)، شريط النظام، الوضع المضغوط والتحديثات التلقائية

شغّل `Setup.exe` للتثبيت القياسي في `C:\Program Files\STORM LIMITS` أو فك ضغط `Portable.zip` وشغّل `STORM LIMITS.exe`.

</div>

</details>

<details>
<summary>हिन्दी</summary>

<div>

**Antigravity में Google Gemini की 5-घंटे और साप्ताहिक सीमा रीसेट के लिए Rust डेस्कटॉप मॉनिटर**

- Windows DPAPI एन्क्रिप्शन और स्वचालित बैकअप (`.bak` / `.bak2`) के साथ मल्टी-अकाउंट Google OAuth 2.0 (PKCE)
- सटीक 5-घंटे और साप्ताहिक गेज, `5h` व `7d` सॉर्टिंग, मॉडल कार्ड और `whenreset.dev/gemini` ग्लोबल रडार
- प्रति-खाता सुरक्षित वॉल्ट: लॉगिन, रिकवरी ई-मेल, पासवर्ड बदलने का रिमाइंडर, 2FA TOTP जनरेटर (30 सेकंड), समाप्ति तिथि, टिप्पणी और प्लान चयन (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: 13 थीम, 13 एक्सेंट रंग, 11 फ़ॉन्ट, 5 नेविगेशन संरचनाएँ, 5 आइकन पैक, 4 लेआउट व्यू, `Ctrl+K` स्मार्ट खोज, 16 भाषाएँ (RTL सहित), सिस्टम ट्रे, कॉम्पैक्ट मोड और स्वचालित अपडेट

मानक इंस्टॉलेशन के लिए `Setup.exe` चलाएँ या `Portable.zip` निकालकर `STORM LIMITS.exe` खोलें।

</div>

</details>

<details>
<summary>বাংলা</summary>

<div>

**Antigravity-তে Google Gemini-এর ৫-ঘণ্টা ও সাপ্তাহিক কোটা রিসেট পর্যবেক্ষণের জন্য Rust ডেস্কটপ মনিটর**

- Windows DPAPI এনক্রিপশন ও স্বয়ংক্রিয় ব্যাকআপ (`.bak` / `.bak2`) সহ একাধিক Google OAuth 2.0 অ্যাকাউন্ট
- নির্ভুল ৫-ঘণ্টা ও সাপ্তাহিক নির্দেশক, `5h` ও `7d` সাজানো, মডেল কার্ড এবং `whenreset.dev/gemini` গ্লোবাল রাডার
- প্রতিটি অ্যাকাউন্টের ভল্ট: লগইন, রিকভারি ই-মেইল, পাসওয়ার্ড পরিবর্তনের রিমাইন্ডার, 2FA TOTP জেনারেটর (৩০ সেকেন্ড), মেয়াদ, মন্তব্য ও প্ল্যান নির্বাচন (`Gemini Pro`, `Gemini Ultra 5X`, `Gemini Ultra 20X`)
- STORM PRISM: ১৩টি থিম, ১৩টি অ্যাকসেন্ট রঙ, ১১টি ফন্ট, ৫টি নেভিগেশন কাঠামো, ৫টি আইকন প্যাক, ৪টি লেআউট ভিউ, `Ctrl+K` স্মার্ট অনুসন্ধান, ১৬টি ভাষা (RTL সহ), সিস্টেম ট্রে, কম্প্যাক্ট মোড ও স্বয়ংক্রিয় আপডেট

`C:\Program Files\STORM LIMITS`-এ ইনস্টল করতে `Setup.exe` চালান অথবা `Portable.zip` আনজিপ করে `STORM LIMITS.exe` চালু করুন।

</div>

</details>

<details>
<summary>日本語</summary>

<div>

**Antigravity の Google Gemini 5時間および週間上限リセットを追跡する軽量 Rust デスクトップモニター**

- Windows DPAPI 暗号化と自動バックアップ (`.bak` / `.bak2`) を備えたマルチアカウント Google OAuth 2.0 (PKCE)
- 正確な 5時間・週間ゲージ、`5h` / `7日` ソート、モデル別表示、および `whenreset.dev/gemini` グローバルレーダー
- アカウント別ボールト: ログイン、再設定用メール、パスワード変更リマインダー、RFC 6238 TOTP 2FA 生成 (30秒更新)、有効期限管理、コメント、プラン選択 (`Gemini Pro` / `Gemini Ultra 5X` / `Gemini Ultra 20X`)
- STORM PRISM: 13 テーマ、13 アクセント、11 フォント、5 ナビ構造、5 アイコンパック、4 レイアウト表示、`Ctrl+K` スマート検索、16 言語 (RTL 対応)、システムトレイ、コンパクト表示、サイレント自動更新

`Setup.exe` を実行して `C:\Program Files\STORM LIMITS` にインストールするか、`Portable.zip` を展開して `STORM LIMITS.exe` を起動してください。

</div>

</details>

<details>
<summary>简体中文</summary>

<div>

**基于 Rust 的轻量级 Windows 桌面监控工具，用于跟踪 Antigravity 中 Google Gemini 的 5 小时与每周额度重置**

- 支持多账号 Google OAuth 2.0 (PKCE)，本地 Windows DPAPI 加密与防崩溃自动备份 (`.bak` / `.bak2`)
- 精准的 5 小时与每周额度仪表、按 `5h` / `7天` 排序、模型卡片及 `whenreset.dev/gemini` 全局重置雷达
- 独立账号凭据库：登录账号、备用邮箱、密码及修改提醒日期、RFC 6238 TOTP 2FA 验证码（30 秒刷新），到期提醒、备注与订阅方案选择（`Gemini Pro` / `Gemini Ultra 5X` / `Gemini Ultra 20X`）
- STORM PRISM：13 套主题、13 种强调色、11 款字体、5 种导航结构、5 套图标包、4 种布局视图、`Ctrl+K` 智能搜索、16 种语言（支持 RTL）、系统托盘、紧凑置顶模式与静默自动更新

运行 `Setup.exe` 安装到 `C:\Program Files\STORM LIMITS`，或解压 `Portable.zip` 并直接运行 `STORM LIMITS.exe`。

</div>

</details>
