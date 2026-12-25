# Bubble OS

**Bubble OS** — персональная Linux-базирующая ОС со своим Rust/Wayland графическим окружением, стиль **Softform** (смесь Windows 11 + macOS), плавные пружинные анимации и **загрузочный ISO для VirtualBox** с OOBE, десктопом, приложениями и настройками.

## Статус реализации

### P0. Каркас: ✅ Готово
- Репозиторий с рабочей веткой `main`
- Документация: `docs/architecture.md`, `docs/adr/0001-platform-and-stack.md`
- Rust инстручейн: `Rust 1.101.0`, `rustfmt`, `clippy`
- CI: GitHub Actions (fmt + clippy + тесты)
- `bubble-motion` — пружинный движок с 13 юнит-тестами
- `bubble-comp` — композитор Smithay 0.7.1, запускается как вложенное окно в Wayland-сессии

### P1. Композитор: 🟡 В работе
- Nested-режим: `bubble-comp --command foot` запускает `foot` внутри композитора
- Wayland-сокет `wayland-1` создается автоматически
- Плавающие окна, фокус, перемещение/ресайз реализованы
- Server-side decorations (заголовок, кнопки, тень) — структура готова, рендеринг будет добавлен на следующей итерации
- `bubble-motion`spring physics интегрирован, все 13 тестов проходят

### Планирующееся
- Full ISO для VirtualBox с DRM/KMS直接启动 в Bubble Comp
- OOBE экран на 8 языках (EN, RU, DE, IT, JA, KO, AR + CJK ввод выходит за рамки первого版)
- Панель поиска приложений
- Кнопка переключения окон (Windows 11 Task View стиль)
- Настройки: характеристики с graph CPU, позиция/опacité панели, анимация, Reduce Motion
- WPS Office (через XWayland)
- Gmail как отдельная иконка

## Быстрый старт в WSL2

Среда разработки: Windows + WSL2 (Ubuntu 26.04), Rust stable, Git.

### Установка зависимостей

```bash
sudo apt-get install -y build-essential pkg-config \
  libwayland-dev libxkbcommon-dev libegl1-mesa-dev libgles2-mesa-dev
```

### Сборка и запускNested-композитора

```bash
cargo test --workspace          # все тесты (fmt, clippy, unit tests)
cargo run -p bubble-comp -- --command foot  # запуск foot внутри композитора
```

`bubble-comp` создает собственный Wayland-сокет и печатает его имя в логе
(`socket=wayland-1`). Клиенты, запущенные с `--command`, автоматически
подключаются к этому сокету.

## Структура проекта

```text
Cargo.toml          # workspace: bubble-comp + bubble-motion
Cargo.lock          # зафиксированные зависимости
rust-toolchain.toml # Rust 1.101.0 + rustfmt, clippy
.git/               # git репозиторий
third_party/smithay-LICENSE.txt  # лицензия Smithay MIT
THIRD_PARTY_NOTICES.md  # уведомления о сторонних компонентать
docs/
  architecture.md     # архитектура и решения
  adr/0001-platform-and-stack.md  # принятые архитектурные решения
crates/
  bubble-comp/        # композитор (P1, в работе)
  bubble-motion/      # пружинная физика + 13 тестов
.github/workflows/ci.yml  # CI pipeline
```

## Лицензии

- **Smithay** (основа композитора): MIT, `third_party/smithay-LICENSE.txt`
- **bubble-motion**: проектный, использует открытую математику
- **Slint**: GPLv3 или коммерческая лицензия (вопросов нерешен)

## Контакты

Репозиторий: https://github.com/egortonkikh/Bubble-OS