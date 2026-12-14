use super::runner::{Guide, Step};
use crate::system::actions::{CommandSpec, Risk};

#[allow(dead_code)]
pub fn all() -> Vec<Guide> {
    vec![
        update_guide(),
        clean_guide(),
        services_guide(),
        network_guide(),
        disk_guide(),
        logs_guide(),
        processes_guide(),
        hardware_guide(),
        users_guide(),
        backup_guide(),
        docker_guide(),
        security_guide(),
        git_guide(),
        ssh_guide(),
        packages_guide(),
        boot_guide(),
        firewall_guide(),
        dns_guide(),
        time_guide(),
        archive_guide(),
        permissions_guide(),
        power_guide(),
    ]
}

fn run(program: &str, args: &[&str], risk: Risk, needs_root: bool) -> Step {
    Step::Run(CommandSpec {
        program: program.into(),
        args: args.iter().map(|a| a.to_string()).collect(),
        risk,
        needs_root,
    })
}

fn run_soft(program: &str, args: &[&str]) -> Step {
    Step::RunSoft(CommandSpec {
        program: program.into(),
        args: args.iter().map(|a| a.to_string()).collect(),
        risk: Risk::Safe,
        needs_root: false,
    })
}

#[allow(dead_code)]
pub fn update_guide() -> Guide {
    Guide {
        id: "update".into(),
        title_ru: "Обновление системы".into(),
        title_en: "System update".into(),
        steps: vec![
            Step::Say("Обновление — это два шага: обновить индексы (apt update), потом поставить пакеты (apt upgrade).".into()),
            Step::Say("Перед началом полезно понять, какая система и сколько места на /.".into()),
            run_soft("sh", &["-c", ". /etc/os-release 2>/dev/null && echo \"$PRETTY_NAME\" || uname -a"]),
            run("df", &["-h", "/"], Risk::Safe, false),
            Step::Say("Проверю обновления пакетов.".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["update".into()],
                risk: Risk::Caution,
                needs_root: true,
            }),
            Step::Say("Список пакетов, которые можно обновить:".into()),
            run_soft("apt", &["list", "--upgradable"]),
            Step::Confirm("Выполнить upgrade (установить обновления)?".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["upgrade".into(), "-y".into()],
                risk: Risk::Caution,
                needs_root: true,
            }),
            Step::Note("Если apt сообщает про удержанные пакеты: sudo apt full-upgrade (осторожно, может менять зависимости).".into()),
            Step::Note("После обновления ядра/критичных библиотек может понадобиться перезагрузка: [ -f /var/run/reboot-required ] && cat /var/run/reboot-required".into()),
            Step::Note("После обновления можно освободить место: lapa guide clean".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn clean_guide() -> Guide {
    Guide {
        id: "clean".into(),
        title_ru: "Очистка системы".into(),
        title_en: "System cleanup".into(),
        steps: vec![
            Step::Say("Аккуратно освободим место: сначала посмотрим, что занимает диск.".into()),
            run("df", &["-h"], Risk::Safe, false),
            Step::Say("Размер кэша APT и журналов:".into()),
            run_soft("du", &["-sh", "/var/cache/apt/archives"]),
            run_soft("journalctl", &["--disk-usage"]),
            Step::Confirm("Выполнить apt autoremove (удалить неиспользуемые зависимости)?".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["autoremove".into(), "-y".into()],
                risk: Risk::Caution,
                needs_root: true,
            }),
            Step::Confirm("Выполнить apt autoclean (удалить старые .deb из кэша)?".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["autoclean".into()],
                risk: Risk::Safe,
                needs_root: true,
            }),
            Step::Confirm("Очистить кэш APT полностью (apt clean)?".into()),
            Step::Run(CommandSpec {
                program: "apt".into(),
                args: vec!["clean".into()],
                risk: Risk::Caution,
                needs_root: true,
            }),
            Step::Note("Журналы systemd: sudo journalctl --vacuum-time=7d  или  --vacuum-size=500M".into()),
            Step::Note("Крупные каталоги в home: du -xh --max-depth=1 ~ | sort -h".into()),
            Step::Note("Docker тоже ест место: lapa guide docker".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn services_guide() -> Guide {
    Guide {
        id: "services".into(),
        title_ru: "Службы systemd".into(),
        title_en: "Systemd services".into(),
        steps: vec![
            Step::Say("systemd управляет службами. Сначала найдём проблемные юниты.".into()),
            run("systemctl", &["--failed", "--no-pager"], Risk::Safe, false),
            Step::Say("Службы в состоянии running:".into()),
            run(
                "systemctl",
                &[
                    "list-units",
                    "--type=service",
                    "--state=running",
                    "--no-pager",
                ],
                Risk::Safe,
                false,
            ),
            Step::Say("Таймеры (автозадачи systemd):".into()),
            run_soft("systemctl", &["list-timers", "--all", "--no-pager"]),
            Step::Note("Детали по юниту: systemctl status <unit> --no-pager".into()),
            Step::Note("Логи по юниту: journalctl -u <unit> -n 100 --no-pager".into()),
            Step::Note("Следить в реальном времени: journalctl -u <unit> -f".into()),
            Step::Note("Включить/выключить автозапуск: sudo systemctl enable|disable <unit>".into()),
            Step::Confirm("Перезапустить NetworkManager (если сеть глючит)?".into()),
            run(
                "systemctl",
                &["restart", "NetworkManager"],
                Risk::Caution,
                true,
            ),
        ],
    }
}

#[allow(dead_code)]
pub fn network_guide() -> Guide {
    Guide {
        id: "network".into(),
        title_ru: "Диагностика сети".into(),
        title_en: "Network diagnostics".into(),
        steps: vec![
            Step::Say("Пойдём по слоям: интерфейсы → маршруты → DNS → интернет.".into()),
            Step::Say("Интерфейсы и адреса:".into()),
            run("ip", &["-br", "addr"], Risk::Safe, false),
            run("ip", &["route"], Risk::Safe, false),
            Step::Say("DNS/резолвер:".into()),
            run_soft("resolvectl", &["status"]),
            Step::Say("Проверим связность (IP, потом DNS):".into()),
            run("ping", &["-c", "2", "-W", "2", "1.1.1.1"], Risk::Safe, false),
            run("ping", &["-c", "2", "-W", "2", "deb.debian.org"], Risk::Safe, false),
            Step::Say("Слушающие порты и соединения:".into()),
            run("ss", &["-tuln"], Risk::Safe, false),
            Step::Say("Соседи/ARP (полезно для LAN):".into()),
            run_soft("ip", &["neigh"]),
            Step::Note("Если ping по IP идёт, а по имени нет — проблема в DNS (см. lapa guide dns).".into()),
            Step::Note("Маршрут до хоста: traceroute <host> или tracepath <host>.".into()),
            Step::Note("Проверить HTTP без браузера: curl -I https://example.com".into()),
            Step::Note("Wi-Fi: nmcli device status ; nmcli device wifi list".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn disk_guide() -> Guide {
    Guide {
        id: "disk".into(),
        title_ru: "Место на диске".into(),
        title_en: "Disk space".into(),
        steps: vec![
            Step::Say("Проверим занятость файловых систем и блочные устройства.".into()),
            run("df", &["-hT"], Risk::Safe, false),
            run("lsblk", &["-o", "NAME,SIZE,FSTYPE,FSUSE%,MOUNTPOINTS"], Risk::Safe, false),
            Step::Say("Крупнейшие каталоги в /var (частый источник проблем):".into()),
            run_soft("du", &["-xh", "--max-depth=1", "/var"]),
            Step::Confirm("Поискать самые крупные каталоги в /home?".into()),
            run("du", &["-xh", "--max-depth=1", "/home"], Risk::Safe, false),
            Step::Say("Свободное место по inode (иногда место есть, а inode кончились):".into()),
            run("df", &["-ih"], Risk::Safe, false),
            Step::Note("Быстро найти большие файлы: find / -xdev -type f -size +500M -ls 2>/dev/null | head".into()),
            Step::Note("Интерактивно: ncdu /  (если установлен).".into()),
            Step::Note("Очистка пакетов/кэша: lapa guide clean ; Docker: lapa guide docker".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn logs_guide() -> Guide {
    Guide {
        id: "logs".into(),
        title_ru: "Логи и ошибки".into(),
        title_en: "Logs and errors".into(),
        steps: vec![
            Step::Say("Смотрим ошибки от свежего к полезному: текущая загрузка → ядро → сервисы.".into()),
            Step::Say("Ошибки текущей загрузки (priority err):".into()),
            run(
                "journalctl",
                &["-p", "3", "-b", "--no-pager"],
                Risk::Safe,
                false,
            ),
            Step::Say("Предупреждения+ошибки текущей загрузки:".into()),
            run_soft("journalctl", &["-p", "4", "-b", "--no-pager", "-n", "100"]),
            Step::Say("Последние записи ядра:".into()),
            run_soft("dmesg", &["--level=err,warn"]),
            Step::Say("Хвост системного лога:".into()),
            run_soft("journalctl", &["-n", "80", "--no-pager"]),
            Step::Note("Фильтр по службе: journalctl -u <unit> -n 100 --no-pager".into()),
            Step::Note("Режим live: journalctl -f".into()),
            Step::Note("Предыдущая загрузка: journalctl -b -1 -p 3 --no-pager".into()),
            Step::Note("Xorg/Wayland сессия: journalctl --user -b --no-pager | tail -n 100".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn processes_guide() -> Guide {
    Guide {
        id: "processes".into(),
        title_ru: "Процессы и нагрузка".into(),
        title_en: "Processes and load".into(),
        steps: vec![
            Step::Say("Смотрим нагрузку, память и кто её ест.".into()),
            run("uptime", &[], Risk::Safe, false),
            run("free", &["-h"], Risk::Safe, false),
            Step::Say("Топ процессов по CPU:".into()),
            run("ps", &["aux", "--sort=-%cpu"], Risk::Safe, false),
            Step::Say("Топ процессов по памяти (RSS):".into()),
            run_soft("ps", &["aux", "--sort=-%mem"]),
            Step::Note("Интерактивно: top или htop (если установлен).".into()),
            Step::Note("Найти процесс: pgrep -af <имя> ; дерево: pstree -ap | head".into()),
            Step::Note("Завершить аккуратно: kill <pid> ; принудительно: kill -9 <pid> (только если уверен).".into()),
            Step::Note("Открытые файлы процесса: lsof -p <pid> (если установлен).".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn hardware_guide() -> Guide {
    Guide {
        id: "hardware".into(),
        title_ru: "Железо и система".into(),
        title_en: "Hardware and system info".into(),
        steps: vec![
            Step::Say("Соберём базовую информацию о системе и железе.".into()),
            run("uname", &["-a"], Risk::Safe, false),
            run_soft("hostnamectl", &[]),
            run_soft("sh", &["-c", ". /etc/os-release 2>/dev/null && cat /etc/os-release | sed -n '1,8p'"]),
            Step::Say("CPU и память:".into()),
            run("lscpu", &[], Risk::Safe, false),
            run("free", &["-h"], Risk::Safe, false),
            Step::Say("Блочные устройства и PCI/USB:".into()),
            run_soft("lsblk", &["-o", "NAME,MODEL,SIZE,TYPE,FSTYPE,MOUNTPOINTS"]),
            run_soft("lspci", &[]),
            run_soft("lsusb", &[]),
            Step::Note("Датчики/температуры: sensors (пакет lm-sensors).".into()),
            Step::Note("GPU: lspci | grep -i vga; NVIDIA: nvidia-smi (если есть).".into()),
            Step::Note("UEFI/BIOS: [ -d /sys/firmware/efi ] && echo UEFI || echo BIOS".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn users_guide() -> Guide {
    Guide {
        id: "users".into(),
        title_ru: "Пользователи и доступ".into(),
        title_en: "Users and access".into(),
        steps: vec![
            Step::Say("Кто я, какие у меня права и кто в системе.".into()),
            run("whoami", &[], Risk::Safe, false),
            run("id", &[], Risk::Safe, false),
            Step::Say("Активные сессии:".into()),
            run_soft("who", &[]),
            run_soft("w", &[]),
            Step::Say("Последние входы:".into()),
            run_soft("last", &["-n", "15"]),
            Step::Note("Список локальных пользователей: getent passwd | cut -d: -f1".into()),
            Step::Note("Группы с sudo: getent group sudo wheel 2>/dev/null".into()),
            Step::Note("Проверка sudo-прав: sudo -l".into()),
            Step::Note("Сменить пароль: passwd ; заблокировать пользователя: sudo usermod -L <user> (осторожно).".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn backup_guide() -> Guide {
    Guide {
        id: "backup".into(),
        title_ru: "Бэкап и архивы".into(),
        title_en: "Backup and archives".into(),
        steps: vec![
            Step::Say("Главное правило бэкапа: проверяй восстановление, а не только создание архива.".into()),
            Step::Note("Создать архив: tar -czf backup-$(date +%F).tar.gz /path/to/dir".into()),
            Step::Note("Распаковать: tar -xzf backup.tar.gz -C /target/dir".into()),
            Step::Note("Посмотреть содержимое: tar -tzf backup.tar.gz | head".into()),
            Step::Note("Синхронизация: rsync -avh --progress SRC/ DST/".into()),
            Step::Note("Зеркало с удалениями (опасно): rsync -avh --delete SRC/ DST/  — сначала сделай dry-run!".into()),
            Step::Say("Проверим наличие инструментов:".into()),
            run_soft("tar", &["--version"]),
            run_soft("rsync", &["--version"]),
            Step::Say("Оценим размер домашнего каталога (для планирования бэкапа):".into()),
            run_soft("du", &["-sh", "."]),
            Step::Note("Перед большим копированием полезно сделать dry-run: rsync -avhn SRC/ DST/".into()),
            Step::Note("Не храни единственную копию бэкапа на том же диске.".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn docker_guide() -> Guide {
    Guide {
        id: "docker".into(),
        title_ru: "Docker: состояние и очистка".into(),
        title_en: "Docker status and cleanup".into(),
        steps: vec![
            Step::Say("Проверим Docker/Compose и текущее состояние.".into()),
            run_soft("docker", &["version", "--format", "{{.Server.Version}}"]),
            run_soft("docker", &["compose", "version"]),
            Step::Say("Контейнеры (все):".into()),
            run_soft("docker", &["ps", "-a", "--format", "table {{.Names}}\t{{.Status}}\t{{.Image}}"]),
            Step::Say("Образы:".into()),
            run_soft("docker", &["images", "--format", "table {{.Repository}}\t{{.Tag}}\t{{.Size}}"]),
            Step::Say("Использование места:".into()),
            run_soft("docker", &["system", "df"]),
            Step::Note("Логи контейнера: docker logs --tail 100 -f <name>".into()),
            Step::Note("Зайти внутрь: docker exec -it <name> sh".into()),
            Step::Confirm("Очистить неиспользуемые данные Docker (docker system prune -f)?".into()),
            run("docker", &["system", "prune", "-f"], Risk::Caution, false),
            Step::Note("Осторожно: для удаления volumes используй docker system prune --volumes (удалит данные томов).".into()),
            Step::Note("Для compose-проекта: docker compose ps / logs / down (в каталоге проекта).".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn security_guide() -> Guide {
    Guide {
        id: "security".into(),
        title_ru: "Базовая безопасность".into(),
        title_en: "Basic security check".into(),
        steps: vec![
            Step::Say("Базовый аудит: открытые порты, firewall, SSH, обновления, входы.".into()),
            Step::Say("Открытые порты и слушающие сервисы:".into()),
            run("ss", &["-tulpn"], Risk::Safe, false),
            Step::Say("Статус firewall/ssh (если установлены):".into()),
            run_soft("ufw", &["status", "verbose"]),
            run_soft("nft", &["list", "ruleset"]),
            run_soft("systemctl", &["status", "ssh", "--no-pager"]),
            run_soft("systemctl", &["status", "sshd", "--no-pager"]),
            Step::Say("Последние входы и неудачные попытки:".into()),
            run_soft("last", &["-n", "15"]),
            run_soft("lastb", &["-n", "10"]),
            Step::Say("Проверка обновлений безопасности/ожидающих пакетов:".into()),
            run_soft("apt", &["list", "--upgradable"]),
            Step::Note("Проверь /etc/ssh/sshd_config: PermitRootLogin, PasswordAuthentication, PubkeyAuthentication.".into()),
            Step::Note("Проверь sudoers: sudo -l ; список sudo-группы: getent group sudo".into()),
            Step::Note("Файлы с SUID (потенциальный риск): find / -xdev -perm -4000 -type f 2>/dev/null | head".into()),
            Step::Note("Автообновления безопасности (Debian/Ubuntu): пакет unattended-upgrades.".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn git_guide() -> Guide {
    Guide {
        id: "git".into(),
        title_ru: "Git: быстрые проверки и помощь".into(),
        title_en: "Git quick checks and help".into(),
        steps: vec![
            Step::Say("Проверим версию Git и базовую конфигурацию (имя, email, origin настроек).".into()),
            run_soft("git", &["--version"]),
            run_soft("git", &["config", "--list", "--show-origin", "--show-scope"]),
            Step::Say("Состояние текущего репозитория (если ты внутри него):".into()),
            run_soft("git", &["status", "-sb"]),
            run_soft("git", &["branch", "-vv"]),
            run_soft("git", &["remote", "-v"]),
            Step::Say("Последние коммиты и изменения:".into()),
            run_soft("git", &["log", "--oneline", "--graph", "--decorate", "-n", "12"]),
            run_soft("git", &["stash", "list"]),
            Step::Note("Посмотреть изменения: git diff  |  staged: git diff --staged".into()),
            Step::Note("Откатить файл в рабочем дереве (осторожно): git restore <file>".into()),
            Step::Note("Временно спрятать изменения: git stash push -m 'wip' ; вернуть: git stash pop".into()),
            Step::Note("Настроить автора: git config --global user.name 'Name' && git config --global user.email 'you@example.com'".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn ssh_guide() -> Guide {
    Guide {
        id: "ssh".into(),
        title_ru: "SSH: ключи и подключение".into(),
        title_en: "SSH keys and connections".into(),
        steps: vec![
            Step::Say("Проверим SSH-клиент, ключи и агент.".into()),
            run_soft("ssh", &["-V"]),
            run_soft("sh", &["-c", "ls -la ~/.ssh 2>/dev/null || echo 'no ~/.ssh directory'"]),
            Step::Say("Агент SSH (какие ключи загружены):".into()),
            run_soft("ssh-add", &["-l"]),
            Step::Say("Публичные ключи (если есть):".into()),
            run_soft("sh", &["-c", "for f in ~/.ssh/*.pub; do [ -f \"$f\" ] && echo --- $f && cat \"$f\"; done 2>/dev/null || true"]),
            Step::Note("Создать современный ключ: ssh-keygen -t ed25519 -C \"you@example.com\"".into()),
            Step::Note("Скопировать ключ на сервер: ssh-copy-id user@host".into()),
            Step::Note("Проверка подключения: ssh -vvv user@host (verbose для диагностики).".into()),
            Step::Note("Конфиг хостов: ~/.ssh/config (Host/HostName/User/Port/IdentityFile/ProxyJump).".into()),
            Step::Note("Права: ~/.ssh должен быть 700, приватные ключи 600, authorized_keys 600.".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn packages_guide() -> Guide {
    Guide {
        id: "packages".into(),
        title_ru: "Пакеты: поиск, информация, файлы".into(),
        title_en: "Packages: search, info, files".into(),
        steps: vec![
            Step::Say("Диагностика пакетного менеджера (APT/dpkg).".into()),
            run_soft("apt", &["--version"]),
            run_soft("dpkg", &["--version"]),
            Step::Say("Проверим незавершённые конфигурации пакетов:".into()),
            run_soft("dpkg", &["--audit"]),
            Step::Say("Пакеты, которые можно обновить:".into()),
            run_soft("apt", &["list", "--upgradable"]),
            Step::Say("Последние действия dpkg (хвост лога):".into()),
            run_soft("sh", &["-c", "tail -n 30 /var/log/dpkg.log 2>/dev/null || echo 'no dpkg.log'"]),
            Step::Note("Поиск пакета: apt search <имя>  |  показать: apt show <пакет>".into()),
            Step::Note("Какой пакет владеет файлом: dpkg -S /path/to/file".into()),
            Step::Note("Список файлов пакета: dpkg -L <пакет>".into()),
            Step::Note("Установленные вручную: apt-mark showmanual | head".into()),
            Step::Note("Починить зависимости: sudo apt -f install  (только если понимаешь последствия).".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn boot_guide() -> Guide {
    Guide {
        id: "boot".into(),
        title_ru: "Загрузка и systemd".into(),
        title_en: "Boot and systemd".into(),
        steps: vec![
            Step::Say("Диагностика загрузки: состояние системы, время старта, проблемные юниты.".into()),
            run_soft("systemctl", &["is-system-running"]),
            run_soft("uptime", &["-p"]),
            run_soft("systemd-analyze", &[]),
            Step::Say("Самые медленные сервисы при старте:".into()),
            run_soft("systemd-analyze", &["blame"]),
            Step::Say("Критическая цепочка загрузки:".into()),
            run_soft("systemd-analyze", &["critical-chain"]),
            Step::Say("Ошибки текущей загрузки:".into()),
            run_soft("journalctl", &["-b", "-p", "3", "--no-pager"]),
            Step::Note("Ошибки прошлой загрузки: journalctl -b -1 -p 3 --no-pager".into()),
            Step::Note("Список таймеров: systemctl list-timers --all --no-pager".into()),
            Step::Note("Ядро/параметры загрузки: cat /proc/cmdline".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn firewall_guide() -> Guide {
    Guide {
        id: "firewall".into(),
        title_ru: "Файрвол и правила".into(),
        title_en: "Firewall and rules".into(),
        steps: vec![
            Step::Say("Проверим, какой firewall активен и какие порты открыты.".into()),
            run_soft("ufw", &["status", "verbose"]),
            run_soft("sh", &["-c", "sudo -n nft list ruleset 2>/dev/null | sed -n '1,120p' || nft list ruleset 2>/dev/null | sed -n '1,120p' || echo 'nft: no access or not available'"]),
            run_soft("sh", &["-c", "sudo -n iptables -S 2>/dev/null | head -n 60 || echo 'iptables: no access or not available'"]),
            Step::Say("Открытые слушающие порты (процессы):".into()),
            run("ss", &["-tulpn"], Risk::Safe, false),
            Step::Note("UFW: sudo ufw allow 22/tcp ; включать только после проверки SSH: sudo ufw enable".into()),
            Step::Note("nftables: правила обычно в /etc/nftables.conf; применить: sudo nft -f /etc/nftables.conf".into()),
            Step::Note("Временно посмотреть счётчики nft: sudo nft list ruleset -a".into()),
            Step::Note("Если сервер удалённый — не закрывай себе SSH-порт.".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn dns_guide() -> Guide {
    Guide {
        id: "dns".into(),
        title_ru: "DNS: диагностика и резолвинг".into(),
        title_en: "DNS diagnostics".into(),
        steps: vec![
            Step::Say("Диагностика DNS: какой резолвер используется и отвечает ли он.".into()),
            run_soft("resolvectl", &["status"]),
            run_soft("cat", &["/etc/resolv.conf"]),
            run_soft("sh", &["-c", "ls -la /etc/resolv.conf 2>/dev/null"]),
            Step::Say("Проверка резолвинга разными инструментами:".into()),
            run_soft("getent", &["hosts", "debian.org"]),
            run_soft("getent", &["hosts", "github.com"]),
            run_soft("dig", &["+short", "debian.org"]),
            run_soft("nslookup", &["debian.org"]),
            Step::Say("Сравнение: прямой IP vs DNS-имя.".into()),
            run_soft("ping", &["-c", "1", "-W", "2", "1.1.1.1"]),
            run_soft("ping", &["-c", "1", "-W", "2", "debian.org"]),
            Step::Note("Если DNS сломан: проверь resolvectl, NetworkManager, VPN/каптивный портал.".into()),
            Step::Note("Проверить конкретный DNS-сервер: dig @1.1.1.1 debian.org".into()),
            Step::Note("Локальный кеш: resolvectl flush-caches (если используешь systemd-resolved).".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn time_guide() -> Guide {
    Guide {
        id: "time".into(),
        title_ru: "Время, часовой пояс, NTP".into(),
        title_en: "Time, timezone, NTP".into(),
        steps: vec![
            Step::Say("Корректное время важно для TLS, логов, cron/timers и пакетных репозиториев.".into()),
            run("date", &["-Is"], Risk::Safe, false),
            run_soft("timedatectl", &["status"]),
            run_soft("chronyc", &["tracking"]),
            run_soft("chronyc", &["sources", "-v"]),
            Step::Note("Список таймзон: timedatectl list-timezones | grep -i <city>".into()),
            Step::Note("Установить таймзону: sudo timedatectl set-timezone Europe/Moscow".into()),
            Step::Note("Включить NTP: sudo timedatectl set-ntp true".into()),
            Step::Note("Если часы уехали сильно — сначала исправь время, потом проверяй TLS/apt.".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn archive_guide() -> Guide {
    Guide {
        id: "archive".into(),
        title_ru: "Архивы и сжатие".into(),
        title_en: "Archives and compression".into(),
        steps: vec![
            Step::Say("Шпаргалка по архивам + проверка установленных инструментов.".into()),
            run_soft("tar", &["--version"]),
            run_soft("zip", &["-v"]),
            run_soft("unzip", &["-v"]),
            run_soft("7z", &[]),
            run_soft("zstd", &["--version"]),
            Step::Note("tar.gz:  создать: tar -czf out.tar.gz DIR  | распаковать: tar -xzf out.tar.gz -C DIR".into()),
            Step::Note("tar.zst (быстро): tar --zstd -cf out.tar.zst DIR  | tar --zstd -xf out.tar.zst".into()),
            Step::Note("zip: zip -r out.zip DIR  | unzip out.zip -d DIR".into()),
            Step::Note("7z: 7z a out.7z DIR  | 7z x out.7z".into()),
            Step::Note("Посмотреть содержимое без распаковки: tar -tf file.tar.gz / unzip -l file.zip / 7z l file.7z".into()),
            Step::Note("Проверить gzip-архив: gzip -t file.gz".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn permissions_guide() -> Guide {
    Guide {
        id: "permissions".into(),
        title_ru: "Права и владельцы файлов".into(),
        title_en: "File permissions and ownership".into(),
        steps: vec![
            Step::Say("Права в Linux: владелец / группа / остальные + специальные биты (suid/sgid/sticky).".into()),
            run("pwd", &[], Risk::Safe, false),
            run("ls", &["-la"], Risk::Safe, false),
            Step::Say("Текущий пользователь, группы и umask:".into()),
            run("id", &[], Risk::Safe, false),
            run_soft("sh", &["-c", "umask"]),
            Step::Say("Пример: права на домашние SSH-файлы (если есть):".into()),
            run_soft("sh", &["-c", "ls -ld ~/.ssh ~/.ssh/* 2>/dev/null | head -n 20 || echo 'no ~/.ssh'"]),
            Step::Note("Сменить права: chmod 644 file / 755 dir ; рекурсивно осторожно: chmod -R ...".into()),
            Step::Note("Сменить владельца: sudo chown user:group file ; рекурсивно: sudo chown -R ...".into()),
            Step::Note("Найти world-writable: find . -xdev -type f -perm -0002 -ls 2>/dev/null | head".into()),
            Step::Note("Найти SUID/SGID: find / -xdev \\( -perm -4000 -o -perm -2000 \\) -type f 2>/dev/null | head".into()),
        ],
    }
}

#[allow(dead_code)]
pub fn power_guide() -> Guide {
    Guide {
        id: "power".into(),
        title_ru: "Питание, батарея, сон".into(),
        title_en: "Power, battery, sleep".into(),
        steps: vec![
            Step::Say("Проверим питание, батарею и настройки сна.".into()),
            run_soft("upower", &["-i", "/org/freedesktop/UPower/devices/battery_BAT0"]),
            run_soft("acpi", &["-V"]),
            run_soft("sh", &["-c", "cat /sys/class/power_supply/BAT0/capacity 2>/dev/null && cat /sys/class/power_supply/BAT0/status 2>/dev/null || true"]),
            Step::Say("Настройки сна/гибернации в systemd/logind:".into()),
            run_soft("systemctl", &["status", "sleep.target", "suspend.target", "hibernate.target", "--no-pager"]),
            run_soft("loginctl", &["show-session", "self"]),
            Step::Note("Запретить сон (временно): sudo systemctl mask sleep.target suspend.target hibernate.target".into()),
            Step::Note("Вернуть: sudo systemctl unmask sleep.target suspend.target hibernate.target".into()),
            Step::Note("Посмотреть события питания: journalctl -u systemd-logind -b --no-pager | tail -n 80".into()),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_guides_have_ids() {
        let guides = all();
        let ids: Vec<&str> = guides.iter().map(|g| g.id.as_str()).collect();
        let mut uniq = ids.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), ids.len(), "guide ids must be unique");
        for want in [
            "update",
            "clean",
            "services",
            "network",
            "disk",
            "logs",
            "processes",
            "hardware",
            "users",
            "backup",
            "docker",
            "security",
            "git",
            "ssh",
            "packages",
            "boot",
            "firewall",
            "dns",
            "time",
            "archive",
            "permissions",
            "power",
        ] {
            assert!(guides.iter().any(|g| g.id == want), "missing guide {want}");
        }
    }

    #[test]
    fn every_guide_has_steps_and_titles() {
        for g in all() {
            assert!(!g.steps.is_empty(), "guide {} has no steps", g.id);
            assert!(!g.title_ru.is_empty());
            assert!(!g.title_en.is_empty());
        }
    }

    #[test]
    fn update_guide_uses_non_interactive_upgrade() {
        let g = update_guide();
        let rendered: Vec<String> = g
            .steps
            .iter()
            .filter_map(|s| match s {
                Step::Run(c) => Some(crate::system::actions::render_command(c)),
                _ => None,
            })
            .collect();
        assert!(rendered.contains(&"sudo apt update".to_string()));
        assert!(rendered.contains(&"sudo apt upgrade -y".to_string()));
    }

    #[test]
    fn clean_guide_uses_non_interactive_autoremove() {
        let g = clean_guide();
        let rendered: Vec<String> = g
            .steps
            .iter()
            .filter_map(|s| match s {
                Step::Run(c) => Some(crate::system::actions::render_command(c)),
                _ => None,
            })
            .collect();
        assert!(rendered.contains(&"sudo apt autoremove -y".to_string()));
        assert!(rendered.contains(&"sudo apt autoclean".to_string()));
    }
}
