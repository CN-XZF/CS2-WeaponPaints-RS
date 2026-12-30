# CS2 WeaponPaints Web · Rust 版

![CS2 配装界面](screenshots/desktop.png)

[手机界面](screenshots/mobile.png) · [深色模式](screenshots/dark.png) · [配装编辑器](screenshots/editor.png)

基于 [woshilapp 的网站](https://github.com/woshilapp/CS2-WeaponPaints-Web-Imporved) 和本地中文缓存版重写的配装网站。Rust、Axum 和 SQLx 负责服务端，浏览器继续使用原 Vue / Vuetify 界面。网页、前端库、图标、基础武器图片及简体中文目录内置在程序中。服务器运行时无需 PHP、Node.js 或 Python。

玩家通过 Steam OpenID 登录，使用原 SteamID64 读取和保存刀具、枪械皮肤、手套、探员、音乐盒、徽章。支持 T / CT 分开配装、五张贴纸、挂件、名称标签、磨损度、图案模板和 StatTrak。原游戏端 [cs2-WeaponPaints 插件](https://github.com/Nereziel/cs2-WeaponPaints/) 和 MySQL 或 MariaDB 仍需单独部署。

## 快速开始

已有 Linux x86-64 运行包可直接阅读[中文部署与回退说明](DEPLOY-CN.md)。从源码构建请安装最新稳定版 Rust 工具链及系统 C 链接器，在项目根目录执行以下命令。

```sh
cargo build --release --locked
cp .env.example .env
chmod 600 .env
# 编辑 .env，设置 DATABASE_URL 和 PUBLIC_URL
./target/release/weaponpaints
```

本机默认访问 http://127.0.0.1:8080/ 。连接已有插件库时先备份并在测试库验证。服务启动只检查表结构，不执行建表或迁移。切换版本后需重新登录。

## 开发验证

```sh
cargo fmt --check
cargo test --locked --release
node --test tests/loadouts.test.js
```

前端测试使用 Node.js 18 或更新版本。数据库集成测试默认跳过。仅在独立的空白测试实例中创建名为 `wp_rs_test` 的数据库，导入 `tests/schema.sql`，用环境变量 `WP_TEST_DATABASE_URL` 指向该库，然后执行以下命令。测试会写入两个测试账号的相关数据，临时创建和删除触发器以模拟写入失败，测试用户需有 TRIGGER 权限。不要向生产账号授予此权限。

```sh
cargo test --locked --release -- --include-ignored
```

## 许可与来源

沿用 [GPL v3](LICENSE)。致谢 [woshilapp](https://github.com/woshilapp)、[Kento](https://github.com/rogeraabbccdd/CS2-WeaponPaints-Web)、[Nereziel](https://github.com/Nereziel/cs2-WeaponPaints/) 及原 PHP 登录库 [SmItH197](https://github.com/SmItH197/SteamAuthentication)。物品目录来自 [ByMykel/CSGO-API](https://github.com/ByMykel/CSGO-API)，其许可见 [data/LICENSE.txt](data/LICENSE.txt)。前端依赖许可位于 `assets/vendor/`。游戏素材和商标归各自权利人。

使用此类插件有游戏服务器登录令牌（GSLT）被封禁的风险。上线前请阅读 [Valve 服务器规则](https://blog.counter-strike.net/index.php/server_guidelines/)。

## 界面与隐私

访客可查看中文目录并试配皮肤。登录前的预览不会写入数据库，登录后请重新选择并保存。已登录玩家的配装优先显示，带有“已装备”标记。未设置的武器展示示例涂装。武器收藏和深色模式偏好保存在当前浏览器本地，同一浏览器上的账号共享这些偏好。页面不会把 Steam 凭据或配装数据写入本地存储。

首页展示图位于 `assets/showcase/`，来自当前目录的 Steam 公开物品图片。更新内置资源后需重新构建 Rust 程序。保留游戏素材原有权利归属。
