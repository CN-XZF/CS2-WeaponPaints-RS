# Rust 配装网站部署与回退

## 环境与数据库

运行包适用于 Linux x86-64，要求 glibc 2.34 或更高版本、libgcc 及系统 CA 证书。其他平台可按 [README](README.md) 从源码构建。网页服务与 CS2 游戏服务可分开运行。游戏端需要 [WeaponPaints 插件](https://github.com/Nereziel/cs2-WeaponPaints/)，两端必须连接同一个插件数据库。网页缩略图只影响网页显示，游戏内效果取决于插件和客户端版本。原项目提示使用插件可能导致 GSLT 被封禁，请先核对 [Valve 指引](https://blog.counter-strike.net/index.php/server_guidelines/)。

1. 备份数据库、原 PHP 配置和站点。新服先让插件创建表。旧服建议用备份的独立副本试运行。不要在生产库执行测试脚本。
2. 为网站单独创建数据库账号，仅授予所需表的 SELECT、INSERT、UPDATE、DELETE 权限。使用本机数据库或受保护的专网。远程连接建议在连接串添加 `?ssl-mode=VERIFY_IDENTITY` 并确保证书可信且域名匹配。禁止公开数据库端口。
3. 服务要求以下 InnoDB 表及完整唯一键。额外的唯一键也须包含对应表所列的全部列，异常时会停止启动。请检查实际插件版本和索引，不要直接删除约束。皮肤表还应具备五个贴纸列 `weapon_sticker_0` 至 `weapon_sticker_4`、`weapon_keychain` 和 `weapon_stattrak_count` 等字段。

| 表 | 唯一键 |
| --- | --- |
| wp_player_skins | steamid, weapon_team, weapon_defindex |
| wp_player_agents | steamid |
| wp_player_knife、wp_player_gloves、wp_player_music、wp_player_pins | steamid, weapon_team |

## 启动

使用独立的非 root 服务用户解压，在解压目录执行以下操作。不要把解压目录设为静态网站根目录。

```sh
cp .env.example .env
chmod 600 .env
# 编辑 .env 后运行
./weaponpaints cache-status
./weaponpaints
```

程序读取当前目录的 `.env`，已有进程环境变量优先。使用服务管理器时将工作目录固定到解压目录。限制配置文件的读取权限，仅给服务用户写入缩略图目录的权限。生产环境建议将程序和配置设为只读。

| 变量 | 用途 |
| --- | --- |
| DATABASE_URL | 必填，格式为 `mysql://用户名:密码@主机:3306/数据库`，用户名或密码中的特殊字符需要百分号编码。 |
| PUBLIC_URL | 外部访问地址，如 `https://skins.example.com` 或 `https://example.com/skins/`。只允许本地回环地址使用 HTTP。 |
| BIND_ADDR | 默认监听 `127.0.0.1:8080`。 |
| STEAM_API_KEY | 可选，只用于查询昵称和头像。留空仍使用 Steam 官方认证。 |
| WP_THUMB_DIR | 默认 `data/thumb-cache`，可直接指向旧版缓存目录。 |
| WP_IMAGE_CDN | 可选，专用 HTTPS 图片域名，可带站点子路径。 |
| WP_CATALOG_DIR | 可选，指向完整的外部简中目录，如 `/opt/wp/data/zh-CN`。默认使用内置快照。 |

在另一终端运行 `curl -fsS http://127.0.0.1:8080/healthz`，正常返回 `ok`。若配置子路径，请一并加到请求路径中。健康检查仅验证程序和数据库连接。

## 公网与登录

建议用独立域名和 HTTPS 反向代理。下面的 Nginx 片段放入已有证书的 HTTPS server 块中。使用子路径时把 location 改为相应路径，保留完整上游 URI。移除该站点旧的 PHP 路由规则，避免截走 `/image.php` 兼容路径。

```nginx
location / {
    proxy_pass http://127.0.0.1:8080;
    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-Proto $scheme;
    proxy_cache off;
    access_log off;
}
```

登录回调来自 `PUBLIC_URL` 下的 `login` 路径。代理必须保留查询参数、Cookie 和 Origin。避免记录登录回调参数、Cookie 或请求正文，禁止对登录、退出和玩家接口做共享缓存。公开站点建议对登录和未命中图片的请求限速。

玩家浏览器和服务端都需能访问 steamcommunity.com。服务端向 Steam OpenID 验证签名，仅使用验证成功的 SteamID64 保存数据。头像与昵称查询依赖 api.steampowered.com，失败时保留已验证身份。网站无需收集玩家密码。Steam 官方服务不可达时无法完成新登录。

会话保存在单进程内存中，有效期 12 小时。旧 PHP 会话不会导入，切换版本或重启程序后需要重新登录。多实例部署需要让同一浏览器的登录发起、回调和后续请求始终进入相同实例。

## 大陆访问与缓存

简体中文目录和页面资源随程序提供。其他语言目录需服务端能访问 GitHub。运行包附带 601 张常用缩略图，源码包可通过命令自行预热。程序按目录白名单从 Steam 获取缺图，校验 PNG 后写入本地，回源失败会跳转到对应的官方图片。若两端都无法访问图片源，未缓存图片可能无法显示。

```sh
./weaponpaints cache-status
./weaponpaints cache-images skins 100 weapon_ak47
./weaponpaints cache-images skins 100
./weaponpaints cache-images all 200
```

分类支持 `skins`、`agents`、`music_kits`、`collectibles`、`stickers`、`keychains` 和 `all`。数字为本次最多尝试的缺图数量。命令可重复运行，不需要连接数据库。可在网络通畅的机器预下载后同步整个缓存目录。注意保留子目录和服务用户读写权限。旧图不会自动清理，定期检查磁盘占用。

可选用国内 CDN，仅对有权分发的图片启用。设置 `WP_IMAGE_CDN=https://img.example.com`，仅代理站点的 `/image.php?k=...`，缓存键须包含 k，只缓存 HTTP 200 的 PNG。不要转发 Cookie 或 Authorization，不要代理其他接口。未配置则同源读取。

中文目录为打包快照。更新时从源码根目录运行 `python3 tools/update_catalogs.py`，需要能访问 [CSGO-API](https://github.com/ByMykel/CSGO-API)。可用 `--source 目录` 读取预下载的六份原始 JSON，缺失的 GitHub 图片仍需联网。在构建机生成完整 `data/zh-CN`，通过 `WP_CATALOG_DIR` 指向新目录并重启，或重新构建。先用 `cache-status` 验证新目录能加载，保留旧目录以便回退。

## 切换与回退

先在测试域名用两名玩家完成 Steam 登录，验证阵营分别保存、第五张贴纸、挂件、手套重置、击杀数保留、刷新和退出。再进服检查插件是否读取新配装。验证通过后切换反向代理并清理旧网页缓存。请勿同时开放两个版本的写入入口。

回退时停止 Rust 服务，将代理切回备份的 PHP 站点并恢复原配置。两个版本共用原配装表，正常回退无需导入旧数据库快照，避免覆盖切换后玩家的新保存。若发现数据异常，先暂停写入并保留现场备份再核对差异。
