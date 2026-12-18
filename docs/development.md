# Разработка

Нужны Rust stable с rustup (минимум 1.97.1), системный линкер, just и Trunk. В macOS установите Xcode Command Line Tools, в Windows — Visual Studio Build Tools с C++ и Windows SDK. В Linux потребуются пакеты разработки X11, Wayland, xkbcommon и udev и рабочий графический драйвер. [Системные зависимости Bevy 0.20.1](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md)

```sh
cargo install just --locked
cargo install trunk --locked
rustup target add wasm32-unknown-unknown
```

Команды выполняются в корне workspace. Зависимости зафиксированы в Cargo.lock. Для локальных итераций профиль dev использует opt-level 1 для проекта и 3 для зависимостей.

Для разработки установите Git-хуки из корня клонированного репозитория.

```sh
cargo install prek --locked
prek install
```

При коммите prek проверяет затронутые файлы. Набор включает проверки файлов и YAML/JSON, сортировку зависимостей Cargo, rustfmt, Clippy и тесты. Для ручного прогона по всем файлам под контролем Git выполните `prek run --all-files`. Сборку для wasm32 проверяет отдельная команда `just check`.

| Команда | Результат |
| --- | --- |
| `just run` | Окно ANTAI 1280×720 |
| `just play` | Запустить готовый бинарник напрямую. После изменения исходников обновите его через `just build` |
| `just dev` | Нативная debug-сборка с BRP и диагностическим UI |
| `just web` | Локальный сервер Trunk и браузер с WebGL2 |
| `just sim [seed] [ticks]` | Выполняет заданное число тактов и выводит seed и tick. По умолчанию 0 и 60 |
| `just check` | Проверка workspace и клиента wasm32 |
| `just test` | Тесты workspace |
| `just lint` | Clippy с предупреждениями как ошибками |
| `just fmt` | Форматирование. Для проверки используйте `cargo fmt --all --check` |
| `just build` | Release-бинарники Desktop и headless в `target/release/` |
| `just build-web` | Готовый WebGL2-сайт в `dist/`. Раздайте каталог по HTTP |

Клиент включает профили Bevy `2d` и `ui`, WebGL2 входит в их `default_platform`. У Bevy отключены default features верхнего уровня. В desktop dev-сборку `bevy_remote` транзитивно включает `bevy_dev_tools` и `bevy_pbr`. Релизный клиент с обычным набором фич обходится без этой цепочки. Trunk должен использовать версию wasm-bindgen из Cargo.lock. [Фичи Bevy 0.20.1](https://docs.rs/crate/bevy/0.20.1/features)

## Codex и Bevy Remote Protocol

Установите сервер для stdio и зарегистрируйте его в конфигурации Codex. Перезапустите сессию из корня проекта.

```sh
cargo install bevy_brp_mcp --version 0.24.0 --locked
codex mcp add bevy -- bevy_brp_mcp
codex mcp list
```

1. Запустите `just dev` или вызовите в MCP `brp_launch` для `antai_game`. Список фич запуска задаёт `workspace.metadata.dev`. Порт по умолчанию 15702 на 127.0.0.1. Для нескольких экземпляров передайте порт в MCP или установите `BRP_EXTRAS_PORT` для процесса.
2. Найдите `Voivode` с помощью `world_find_entities_by_name`. Используйте возвращённый ID для чтения и изменения отражаемых компонентов через BRP. Для проверки изменения позиции прочитайте Transform, измените translation, сделайте снимок, затем верните исходное значение.
3. Вызовите `brp_extras_screenshot` с абсолютным путём к PNG и портом процесса. Откройте PNG, проверьте фон, положение воеводы и дружины и диагностический текст. Измените размер окна и повторите. Для Web откройте страницу и сравните сцену с нативной.
4. Для проверки ввода используйте `brp_extras_send_keys`, для метрик — `brp_extras_get_diagnostics`. Список методов запущенного приложения возвращает `rpc.discover`. Завершите проверяемый процесс через `brp_extras_shutdown`.

Прямой запрос для проверки соединения:

```sh
curl -sS http://localhost:15702/ -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"rpc.discover"}'
```

Плагин BRP подключается только на desktop при feature `dev` и включённых debug assertions. При стандартном `--release` регистрация плагина исключена даже с feature `dev`. Для проверки закройте dev-экземпляр, запустите release и повторите запрос к тому же порту. [bevy_brp_extras 0.24.0](https://docs.rs/bevy_brp_extras/0.24.0) · [bevy_brp_mcp 0.24.0](https://crates.io/crates/bevy_brp_mcp/0.24.0)
