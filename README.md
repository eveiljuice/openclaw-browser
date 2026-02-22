# 🤌 OpenClaw Browser

Минималистичный браузер с AI-сайдбаром на базе OpenClaw.

**Стек:** Rust + wry + tao

## Структура

```
openclaw-browser/
├── Cargo.toml
├── src/
│   └── main.rs          # Главный файл — окно, вкладки, layout
├── ui/
│   ├── chrome.html      # Tab bar + адресная строка
│   └── sidebar.html     # OpenClaw чат-сайдбар
└── README.md
```

## Архитектура

```
┌──────────────────────────────────────────────────┐
│  chrome.html (tabs + navbar)                      │
├────────────────────────────────┬──────────────────┤
│                                │                  │
│  WebView (активная вкладка)    │  sidebar.html    │
│  — обычный браузинг            │  — OpenClaw чат  │
│                                │                  │
│                                │  Gateway API     │
│                                │  localhost:4152   │
└────────────────────────────────┴──────────────────┘
```

- **chrome.html** — рендерит вкладки и адресную строку, общается с Rust через IPC
- **WebView tabs** — по одному WebView на вкладку, переключение через visibility
- **sidebar.html** — чат с OpenClaw Gateway через HTTP API

## Зависимости (система)

### Linux
```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev
```

### macOS
Встроенный WebKit — ничего не нужно.

### Windows
Edge WebView2 Runtime (обычно уже установлен).

## Сборка

```bash
cargo build --release
```

Бинарник: `target/release/openclaw-browser` (~5-10 MB)

## Запуск

```bash
# Сначала запустить OpenClaw Gateway
openclaw gateway start

# Запустить браузер
cargo run
```

## Что работает

- [x] Вкладки (новая, закрыть, переключить)
- [x] Адресная строка с навигацией
- [x] Кнопки назад/вперёд/обновить
- [x] OpenClaw сайдбар (чат)
- [x] Скрытие/показ сайдбара
- [x] Контекст текущей страницы в чате
- [x] Ресайз окна

## TODO

- [ ] Favicon в вкладках
- [ ] History
- [ ] Bookmarks
- [ ] Ctrl+T / Ctrl+W горячие клавиши
- [ ] Передача содержимого страницы в сайдбар (content extraction)
- [ ] Агентные действия (OpenClaw управляет страницей через JS injection)
- [ ] Настройки (домашняя страница, тема)
- [ ] Профили
