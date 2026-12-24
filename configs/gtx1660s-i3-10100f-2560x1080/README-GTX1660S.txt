AURA v1.1.6 — настройка для GTX 1660 Super (6 ГБ) + i3-10100F + 2560x1080 (21:9)

1. Подготовка Windows (обязательно против медленной загрузки текстур):
   - Игра должна быть на SSD.
   - Сумма RAM + файл подкачки >= 32 ГБ (лучше 40 ГБ). При 16 ГБ RAM задай файл подкачки 24576 МБ на SSD и перезагрузи ПК.
   - В Aura Launcher (главная страница) нажми "Apply fix" в блоке NVIDIA crash fix (ставит shader heap ровно 1024 MiB, просит права администратора один раз). Повторяй после обновления драйвера.
   - При обновлении с другой версии удали папку cache\ (data\7952987A\saves не трогай) и дождись 100% подготовки шейдеров.

2. Куда копировать файлы:
   - settings.ini -> data\7952987A\settings.ini
   - options.ini  -> корень папки AURA (если используешь launch-aura.ps1 / aura.cmd)
   - uw-options.ini -> ultrawide\uw-options.ini (если включаешь тоггл Ultrawide; для 21:9 разрешений из списка larp-ultrawide включается сам)
   - OptiScaler.ini -> optiscaler\OptiScaler.ini рядом с nvngx.dll (только если хочешь тестировать settings-optiscaler.ini)

3. Масштабирование 21:9 (для монитора 2560x1080):
   - 2560x1080 — нативно (тяжело для 6 ГБ VRAM)
   - 2144x900  — чуть ниже нативного
   - 1920x810  — рекомендуемый баланс чёткости и FPS
   - 1680x720  — если нужен запас FPS/VRAM
   - 1280x540  — максимум FPS

4. Переключение генерации кадров и OptiScaler:
   - По умолчанию в settings.ini стоит upscaler = fsr + frame_generator = fsr + 2x (автор AURA v1.1.6 рекомендует на GTX 16xx именно FSR вместо OptiScaler для минимума артефактов и крашей).
   - Если по F9 строка VRAM упирается в потолок — смени texture_detail на "2 levels down" (в F10) или снизь stream_budget до 2000.
   - Чтобы проверить OptiScaler: переименуй settings-optiscaler.ini в settings.ini и положи OptiScaler.ini рядом с optiscaler\nvngx.dll. В F10 доступны генераторы fsr, mvfg и anr (xess на GTX 1660S не ставь — чаще артефактит).
   - Если при включённой генерации есть артефакты/дёрганье: проверь без FG (frame_generation = off), затем верни 2x и при необходимости задай LARP_PACE_FPS чуть ниже реального FPS.
