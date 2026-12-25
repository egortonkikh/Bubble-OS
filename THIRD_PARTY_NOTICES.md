# Сторонние компоненты Bubble OS

Bubble OS использует открытые библиотеки и заимствует отдельные фрагменты
кода. Ниже перечислены компоненты, требующие сохранения уведомления об
авторских правах.

## Smithay

- Сайт: https://github.com/Smithay/smithay
- Версия, использованная как основа: `v0.7.1`
- Лицензия: MIT (полный текст — `third_party/smithay-LICENSE.txt`)
- Copyright (c) 2017 Victor Berger and Victoria Brekenfeld

Модули `crates/bubble-comp/src/{state,winit,input,grabs,handlers}` адаптированы
из примера `smallvil` из репозитория Smithay (каталог `smallvil/`). Изменения:
переименование типов, собственный запуск и логирование, цвет фона, удалён
автозапуск `weston-terminal`.
