---
name: storm-team-limits
description: Проектный AAA-совет STORM TEAM v7.0 для STORM LIMITS (46 Master/Principal/Tier-1 специалистов, Rust-First по подтверждению, утвержденный дизайн STORM HYPER VELVET 2.0.0 + межпроектная сверка audit-design, 3-фазный цикл Audit->Build->Verify).
---

# STORM TEAM Project Council: STORM LIMITS (46 специалистов, Tier-1)

> **СТАНДАРТ КОМАНДЫ**: Все специалисты во всех 97 отдельных профильных командах (11 дивизионов) соответствуют исключительно высочайшему профессиональному уровню (Master / Principal / Tier-1), обладают безупречной репутацией, глубокой экспертизой, культурой речи и способностью выдавать результат мирового класса.

- **Архетип(ы)**: `desktop_app, unified_ecosystem_design, windows_native`
- **Стек**: `.NET / C#, HTML/CSS Web UI, Rust, TypeScript/JavaScript`
- **Баланс SoD**: `GOVERNANCE=8`, `AUTHOR=21`, `VERIFIER=13`, `OPS=4`
- **Кластер(ы) синергии**: Кластер C: Системные утилиты ОС, Сети/VPN/Прокси, Устройства и Оптимизация
- **Смежные продукты STORM**: STORM CONNECT, STORM DRIVER, STORM RECOVERY, STORM KEYS, STORM WINDOS, STORM COMPUTER, STORM ASUS RT-87U, STORM UGOOS AM9 PRO
- **Мастер-реестр**: `F:\STORM TEAM\` (v7.0, 11 дивизионов, 97 отдельных профильных команд, 426 ролей; каноническая беседа `bcb38095-c393-475d-ab88-9268f8d087c9`)

## Обязательные инварианты
1. **Стандарт Master / Principal / Tier-1**: каждый специалист работает на уровне мирового класса, с безупречной репутацией, культурой речи и проверяемыми фактами.
2. **Стратегия Rust-First (с обязательным подтверждением)**: целевой стек экосистемы - `Rust` (включая перевод решений с других движков), но переписывать существующий проект на Rust разрешено СТРОГО после явного подтверждения пользователя; без запроса продолжаем развивать текущий стек.
3. **Утвержденный дизайн `STORM HYPER VELVET 2.0.0` и межпроектная сверка** (`F:\STORM TEAM\standards\ECOSYSTEM_UNIFICATION.md`, `design_system_manifest.json`, `storm_hyper_velvet.css`, `storm_uniform_icon_grid.js`): `STORM AURORA FLUID NEXT` = компактность `HYPER COMPACT PRO` (`30px` контролы, `7px` радиус, `28px` статусбар) + выделение `VELVET NEUMORPH` + **тонкая `1px` видимая огранка полей** (`--f-width: 1px`), всегда **жирные названия полей и столбцов** (`.hv-field-label`), гармоничные цвета кнопок с единым белым текстом `#ffffff` (0 резких перепадов цвета текста), **0 сокращений** (`Синхронизация`, не `Синхр.`), **плитки иконок до 3 строк по полным словам с единым авторазмером**, уникальные многоцветные иконки `--ico-*` (`16x16..1024x1024`, Закон 61, 0 дублирования), 60-120 FPS (`prefers-reduced-motion`), 9 тем ALL CAPS, 13 акцентов, 11 шрифтов, 16 языков + RTL (`auto` ОС), установщик `STORM CONNECT`, Single-Instance, корректное `[X]`, память окон, версии без `v`. Обязательна межпроектная сверка `python "F:\STORM TEAM\tools\storm_team_cli.py" audit-design --projects <DIR_A> <DIR_B>`.
4. **Синергия программ** (`F:\STORM TEAM\standards\SYNERGY_MATRIX.md`): объединяй смежные сценарии и общие библиотеки/крейты с соседними продуктами STORM вместо дублирования.
5. **3-фазный AAA-цикл с Separation of Duties**: `Phase 1: Audit & Blueprint` -> `Phase 2: Build & Integrate (AUTHOR)` -> `Phase 3: Verify & Release Gate (VERIFIER + OPS)`. Автор никогда не закрывает свой собственный тикет.
6. **Тихий фон и лимиты**: `STORM_QA_SILENT_BG=1`, `BelowNormal`, >=1 свободное ядро ЦП, только ASCII `-` (`#2093`).

## Состав совета по профильным командам

### Команда 1: Команда высшего руководства, стратегии и управления прибыльностью (Executive & P&L Management)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-creative-editorial-profile-directors` | Креативные, редакционные и профильные директора | `GOVERNANCE` | `ui/styles.css, ui/index.html, assets/screenshots/*, README.md` |

### Команда 2: Команда продюсирования, проектного и программного менеджмента (Production, TPM & Delivery)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-product-manager` | Продуктовые менеджеры и владельцы продуктов | `GOVERNANCE` | `README.md, ui/index.html, ui/guide.js, WORK/RELEASE_NOTES_*.md` |
| `limits-producer-tpm-delivery` | Продюсеры и программные менеджеры | `GOVERNANCE` | `Cargo.toml, installer/StormLimits.Installer.csproj, WORK/RELEASE_NOTES_*.md` |

### Команда 4: Команда юридического сопровождения, регистрации бизнеса и комплаенса (Legal & Corporate Incorporation)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-ip-trademark-patent-attorney` | Юристы по интеллектуальной собственности и патентные поверенные | `VERIFIER` | `README.md, Cargo.toml, assets/AppIcon.ico, assets/icon.png` |
| `limits-copyright-media-oss-licensing-lawyer` | Юристы по авторскому праву, СМИ, кино, архивам и лицензированию | `VERIFIER` | `Cargo.toml, Cargo.lock, assets/fonts/*, README.md` |

### Команда 6: Команда технической документации, инструкций, регламентов и базы знаний (Documentation, Manuals & SOPs)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-technical-writer` | Технические писатели | `AUTHOR` | `README.md, WORK/RELEASE_NOTES_*.md, .agents/storm_design_parity.json` |
| `limits-user-manual-helpcenter-writer` | Авторы пользовательских инструкций и руководств | `AUTHOR` | `ui/guide.js, assets/guide/*, ui/i18n.js` |

### Команда 10: Команда разработки игровых консолей (Game Console System Engineering)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-lead-system-architect` | Главный системный архитектор | `GOVERNANCE` | `src/main.rs, src/models.rs, src/storage.rs, Cargo.toml` |

### Команда 19: Команда разработки собственных операционных систем, ядра и драйверов (Custom OS, Kernel & Drivers)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-os-shell-runtime-engineer` | Разработчики графических оболочек и системных служб ОС | `AUTHOR` | `src/main.rs, src/tray.rs, src/taskbar.rs` |

### Команда 20: Команда разработки под Windows (Legacy XP - Windows 11+) (Dedicated Windows Engineering - Legacy XP to Windows 11+)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-windows-native-win32-directx-architect` | Ведущие архитекторы и разработчики Windows (Win32, COM, WinUI, DirectX 9-12) | `AUTHOR` | `src/main.rs, src/tray.rs, src/taskbar.rs, build.rs` |
| `limits-windows-legacy-xp-to-win10-compat-engineer` | Инженеры поддержки старых версий Windows (Legacy XP, Vista, 7, 8/8.1, ранние 10) | `AUTHOR` | `src/main.rs, src/storage.rs, src/tray.rs, build.rs` |
| `limits-windows-installer-msix-services-engineer` | Инженеры системной интеграции и дистрибуции Windows (MSI/EXE/MSIX, службы, подпись) | `OPS` | `installer/Program.cs, installer/StormLimits.Installer.csproj, installer/app.manifest` |

### Команда 25: Команда разработки прикладных и корпоративных систем (Application & Enterprise Software)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-software-architect-tech-lead` | Архитекторы ПО и технические лиды | `GOVERNANCE` | `src/quota.rs, src/oauth.rs, src/storage.rs, src/models.rs` |
| `limits-application-systems-engineer` | Разработчики прикладных и корпоративных систем | `AUTHOR` | `src/quota.rs, src/totp.rs, src/whenreset.rs, src/models.rs` |
| `limits-client-crossplatform-engineer` | Клиентские и кроссплатформенные разработчики | `AUTHOR` | `src/storage.rs, src/models.rs, src/main.rs, src/embedded_fonts.rs` |

### Команда 26: Команда создания и дизайна сайтов (Web Design & Website Development)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-frontend-layout-engineer` | Фронтенд-разработчики и верстальщики | `AUTHOR` | `ui/index.html, ui/styles.css, ui/app.js, ui/storm_uniform_icon_grid.js` |
| `limits-web-perf-a11y-specialist` | Инженеры производительности и доступности веба | `VERIFIER` | `ui/styles.css, ui/app.js, ui/index.html, ui/fonts.css` |

### Команда 27: Команда бэкенда, облачных сервисов, API и баз данных (Backend, Distributed Systems & DBA)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-backend-netcode-distributed-engineer` | Бэкенд-, сетевые и распределенные разработчики | `AUTHOR` | `src/oauth.rs, src/quota.rs, src/whenreset.rs, src/updater.rs` |

### Команда 28: Команда оптимизации, портирования и обратной совместимости (Performance Optimization & Porting)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-low-level-performance-engineer` | Инженеры низкоуровневой оптимизации | `AUTHOR` | `src/main.rs, src/quota.rs, src/embedded_fonts.rs, Cargo.toml` |
| `limits-legacy-os-compat-engineer` | Инженеры поддержки устаревших ОС | `AUTHOR` | `src/storage.rs, src/main.rs, ui/fonts.css` |
| `limits-cross-platform-porting-engineer` | Инженеры кроссплатформенного портирования | `AUTHOR` | `Cargo.toml, src/storage.rs, src/models.rs` |

### Команда 29: Команда внедрения, упаковки и системной интеграции (Enterprise Deployment & Rollout)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-packaging-installer-engineer` | Инженеры упаковки и дистрибуции | `OPS` | `installer/Program.cs, installer/StormLimits.Installer.csproj, build.rs` |

### Команда 34: Команда облачной инфраструктуры, дата-центров, DevOps и SRE (Cloud, Data Centers, DevOps & SRE)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-devops-cicd-release-engineer` | DevOps и инженеры сборки/релизов | `OPS` | `Cargo.toml, build.rs, installer/StormLimits.Installer.csproj, WORK/` |
| `limits-sre-reliability-engineer` | Инженеры надежности | `VERIFIER` | `src/storage.rs, src/quota.rs, src/whenreset.rs, src/updater.rs` |

### Команда 36: Команда кибербезопасности, криптографии, DRM и античита (Cybersecurity, AppSec & Anti-Cheat)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-hardware-security-crypto-architect` | Архитекторы аппаратной безопасности и криптографы | `AUTHOR` | `src/storage.rs, src/totp.rs, src/oauth.rs, src/updater.rs` |
| `limits-appsec-devsecops-engineer` | Инженеры AppSec, DevSecOps и Cloud Security | `VERIFIER` | `src/oauth.rs, src/updater.rs, src/main.rs, ui/app.js` |
| `limits-red-team-pentester` | Red Team | `VERIFIER` | `src/oauth.rs, src/updater.rs, src/main.rs, ui/app.js` |

### Команда 37: Команда корпоративной безопасности, защиты от утечек и непрерывности бизнеса (Corporate Security & Anti-Leak)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-antileak-dlp-ip-protection-officer` | Специалисты по защите от утечек и охране коммерческой тайны | `VERIFIER` | `build.rs, src/oauth.rs, src/storage.rs, .gitignore` |

### Команда 48: Команда единого дизайна экосистемы, совместной работы, современных цветных иконок и текстур (Unified Ecosystem Design, Color Icons & Textures)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-chief-unified-design-ecosystem-architect` | Главные архитекторы единого дизайна и визуальной экосистемы | `GOVERNANCE` | `ui/styles.css, ui/index.html, .agents/storm_design_parity.json, src/models.rs` |
| `limits-ecosystem-continuity-crossdevice-designer` | Архитекторы экосистемного взаимодействия и бесшовной связки продуктов | `AUTHOR` | `src/storage.rs, src/models.rs, ui/app.js, ui/index.html` |
| `limits-realtime-collaboration-designops-specialist` | Специалисты по дизайну совместной работы и коллективных пространств | `AUTHOR` | `ui/styles.css, ui/app.js, .agents/storm_design_parity.json` |
| `limits-master-modern-fullcolor-iconographer` | Мастера современных красивых цветных иконок | `AUTHOR` | `ui/index.html, ui/styles.css, ui/app.js, assets/icon.png` |
| `limits-master-surface-ui-pbr-texture-artist` | Мастера цифровых, интерфейсных и художественных текстур | `AUTHOR` | `ui/styles.css, ui/index.html, assets/AppIcon.ico` |
| `limits-design-tokens-asset-consistency-auditor` | Хранители дизайн-токенов, библиотек и визуальной целостности | `VERIFIER` | `ui/styles.css, ui/index.html, ui/app.js, .agents/storm_design_parity.json` |

### Команда 49: Команда улучшения, аудита и полировки интерфейсов (UI/UX Audit, Polish & Design Systems)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-product-ux-ui-xr-designer` | Продуктовые, UX/UI- и XR-дизайнеры | `AUTHOR` | `ui/index.html, ui/styles.css, ui/app.js, ui/guide.js` |
| `limits-ui-ux-audit-polish-cro-designer` | Специалисты по аудиту, редизайну и полировке интерфейсов | `VERIFIER` | `ui/styles.css, ui/index.html, ui/app.js, assets/screenshots/*` |
| `limits-design-systems-typography-motion-engineer` | Инженеры дизайн-систем, типографики и микроанимаций UI | `GOVERNANCE` | `ui/styles.css, ui/fonts.css, ui/storm_uniform_icon_grid.js, assets/fonts/*` |
| `limits-ux-writer-content-designer` | UX-писатели | `AUTHOR` | `ui/i18n.js, ui/guide.js, ui/index.html, README.md` |

### Команда 50: Команда QA, кроссплатформенного тестирования, совместимости и исследований (QA, Compatibility & User Research)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-qa-functional-systems-tester` | Функциональные, системные, веб- и игровые QA-инженеры | `VERIFIER` | `src/quota.rs, src/totp.rs, src/storage.rs, ui/app.js` |
| `limits-qa-compat-legacy-engineer` | Инженеры тестирования совместимости | `VERIFIER` | `src/main.rs, src/tray.rs, installer/Program.cs, ui/styles.css` |
| `limits-qa-automation-sdet` | Инженеры автоматизации и нагрузочного тестирования | `VERIFIER` | `src/storage.rs, src/quota.rs, src/updater.rs, src/whenreset.rs` |

### Команда 65: Команда локализации и интернационализации игр, ПО, сайтов и медиа (Localization & I18n)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-i18n-l10n-cat-engineer` | Инженеры интернационализации, локализации и CAT/TMS | `AUTHOR` | `ui/i18n.js, ui/app.js, src/storage.rs, installer/Program.cs` |
| `limits-lead-linguist-translator-transcreator` | Ведущие лингвисты, переводчики и транскреаторы | `AUTHOR` | `ui/i18n.js, ui/guide.js, installer/Program.cs, README.md` |
| `limits-lqa-lead-tester` | Тестировщики и лиды локализации | `VERIFIER` | `ui/i18n.js, ui/index.html, installer/Program.cs, README.md` |

### Команда 69: Команда цифрового наследия и архивирования (Digital Preservation & Archiving)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-dam-longterm-storage-engineer` | Инженеры систем хранения и DAM | `OPS` | `assets/*, Files/*, WORK/RELEASE_NOTES_*.md` |

### Команда 95: Команда лаборатории доступности и ассистивных технологий (Accessibility & Assistive Tech Lab)

| Agent ID | Роль (RU) | SoD | Фокус |
| :--- | :--- | :---: | :--- |
| `limits-a11y-digital-architect` | Специалисты по цифровой доступности игр, ОС, книг, журналов и веба | `GOVERNANCE` | `ui/styles.css, ui/index.html, ui/app.js, ui/i18n.js` |

## Протокол запуска
- Вызывай профильных агентов через `invoke_subagent` (`Model="flash"` для сбора фактов и аудита) или параллельно через `run_workflow`.
- После первичного скаффолдинга замени общие фокусные пути точными директориями/файлами проекта и дополни специфические метрики.
- Проверяй валидность плагина командой: `python "F:\STORM TEAM\tools\storm_team_cli.py" validate --target "<PLUGIN_DIR>"`.
