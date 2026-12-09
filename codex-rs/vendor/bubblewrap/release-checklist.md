<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

bubblewrap 发布检查清单
============================

* 在 `NEWS.md` 中汇总发行说明（release notes）
* 更新 `meson.build` 中的版本号和 `NEWS.md` 中的发布日期
* 提交更改
* `meson dist -C ${builddir}`
* 进行最后的冒烟测试（smoke-testing），例如更新软件包，然后安装并测试
* `git evtag sign v$VERSION`
    * 在标签（tag）消息中包含 `NEWS.md` 中的发行说明
* `git push --atomic origin main v$VERSION`
* https://github.com/containers/bubblewrap/releases/new
    * 在“标签版本（Tag version）”框中填写新版本的标签
    * 标题：`$VERSION`
    * 将发行说明复制到描述中
    * 上传使用 `meson dist` 构建的 tar 归档包（tarball）
    * 获取 tar 归档包的 `sha256sum` 并将其追加到描述中
    * `Publish release`