---
name: skill-installer
description: Install Codex skills into $CODEX_HOME/skills from a curated list or a GitHub repo path. Use when a user asks to list installable skills, install a curated skill, or install a skill from another repo (including private repos).
metadata:
  short-description: Install curated skills from openai/skills or other repos
---
<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->


# 技能（Skill）安装器

帮助安装技能。默认从 https://github.com/openai/skills/tree/main/skills/.curated 安装，但用户也可以提供其他位置。实验性技能位于 https://github.com/openai/skills/tree/main/skills/.experimental，可采用相同方式安装。

根据任务使用辅助脚本：
- 当用户询问有哪些可用技能，或使用此技能但未指定要做什么时，列出技能。默认列出 `.curated` 中的技能，但当用户询问实验性技能时，可以传入 `--path skills/.experimental`。
- 当用户提供技能名称时，从精选列表（curated list）中安装。
- 当用户提供 GitHub 仓库（repo）/路径时，从其他仓库安装（包括私有仓库）。

使用辅助脚本安装技能。

## 沟通

列出技能时，根据用户请求的上下文，按大致如下的格式输出。如果用户询问实验性技能，则列出 `.experimental` 而不是 `.curated` 中的技能，并相应标明来源：
"""
来自 {repo} 的技能：
1. skill-1
2. skill-2（已安装）
3. ...
您想安装哪些技能？
"""

安装技能后，告知用户该技能将在下一轮对话中可用。

## 脚本

所有这些脚本都需要使用网络，因此在沙箱（sandbox）中运行时，请申请提升权限（escalation）。

- `scripts/list-skills.py`（输出技能列表，并标注已安装的技能）
- `scripts/list-skills.py --format json`
- 示例（实验性技能列表）：`scripts/list-skills.py --path skills/.experimental`
- `scripts/install-skill-from-github.py --repo <owner>/<repo> --path <path/to/skill> [<path/to/skill> ...]`
- `scripts/install-skill-from-github.py --url https://github.com/<owner>/<repo>/tree/<ref>/<path>`
- 示例（实验性技能）：`scripts/install-skill-from-github.py --repo openai/skills --path skills/.experimental/<skill-name>`

## 行为与选项

- 对于公开的 GitHub 仓库，默认直接下载。
- 如果下载因身份验证/权限错误而失败，则回退到 git 稀疏检出（sparse checkout）。
- 如果目标技能目录已存在，则中止。
- 安装到 `$CODEX_HOME/skills/<skill-name>`（默认位置为 `~/.codex/skills`）。
- 提供多个 `--path` 值可在一次运行中安装多个技能；除非提供 `--name`，否则每个技能均以其路径的末级名称命名。
- 选项：`--ref <ref>`（默认为 `main`）、`--dest <path>`、`--method auto|download|git`。

## 注意事项

- 精选列表通过 GitHub API 从 `https://github.com/openai/skills/tree/main/skills/.curated` 获取。如果无法获取，请说明错误并退出。
- 可通过现有的 git 凭据访问私有 GitHub 仓库，也可选择使用 `GITHUB_TOKEN`/`GH_TOKEN` 进行下载。
- Git 回退方式会先尝试 HTTPS，再尝试 SSH。
- https://github.com/openai/skills/tree/main/skills/.system 中的技能已预安装，因此无需帮助用户安装这些技能。如果用户提出安装请求，只需解释这一点。如果用户坚持安装，可以下载并覆盖。
- 已安装状态的标注依据 `$CODEX_HOME/skills` 中的内容。