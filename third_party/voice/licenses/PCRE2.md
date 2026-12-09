<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

PCRE2 许可证（Licence）
=============

| SPDX-License-Identifier: | BSD-3-Clause WITH PCRE2-exception |
|---------|-------|

PCRE2 是一个支持正则表达式（Regular Expression）的函数库（Library），其语法和语义尽可能接近 Perl 5 语言的语法和语义。

PCRE2 10.00 及更高版本按照下文所述的“BSD”许可证条款分发，但对某些二进制再分发（Binary Redistribution）设有一项豁免。PCRE2 的文档位于 "doc" 目录中，按照与软件本身相同的条款分发。testdata 目录中的数据不受版权保护，属于公有领域（Public Domain）。

基本库函数以 C 编写，可独立运行。发行包还包含一个即时编译器（Just-In-Time Compiler），可用于优化模式匹配（Pattern Matching）。这是一项可选功能，构建库时可以省略。即时编译器单独按照“2-clause BSD”许可证授权。


版权
---------

### 基本库函数

    作者：            Philip Hazel
    电子邮件本地部分：Philip.Hazel
    电子邮件域名：    gmail.com

    已从英国剑桥的剑桥大学计算服务中心退休。

    版权 (c) 1997-2007 剑桥大学
    版权 (c) 2007-2024 Philip Hazel
    保留所有权利。

### PCRE2 即时编译支持

    作者：            Zoltan Herczeg
    电子邮件本地部分：hzmester
    电子邮件域名：    freemail.hu

    版权 (c) 2010-2024 Zoltan Herczeg
    保留所有权利。

### 无栈（Stack-less）即时编译器

    作者：            Zoltan Herczeg
    电子邮件本地部分：hzmester
    电子邮件域名：    freemail.hu

    版权 (c) 2009-2024 Zoltan Herczeg
    保留所有权利。

`deps/sljit` 目录中的代码有其自己的 LICENSE 文件。

### 所有其他贡献

许多其他贡献者参与了 PCRE2 的编写。由于 PCRE2 从未要求签署贡献者许可协议（Contributor Licensing Agreement）或其他版权转让协议，所有贡献的版权均由各原始贡献者或其雇主保留。


“BSD”许可证
-----------------

只要满足以下条件，就允许以源代码和二进制形式再分发和使用，无论是否经过修改：

* 再分发源代码时，必须保留上述版权声明、本条件列表以及下述免责声明。

* 以二进制形式再分发时，必须在随发行包提供的文档和/或其他材料中重现上述版权声明、本条件列表以及下述免责声明。

* 未经事先明确的书面许可，不得使用剑桥大学的名称或任何贡献者的姓名，为本软件的衍生产品背书或进行推广。

本软件由版权持有人和贡献者按“原样”提供，不提供任何明示或默示的保证，包括但不限于对适销性和特定用途适用性的默示保证。在任何情况下，版权持有人或贡献者均不对因使用本软件而以任何方式产生的任何直接、间接、附带、特殊、惩罚性或后果性损害（包括但不限于采购替代商品或服务；使用、数据或利润的损失；或业务中断）承担责任，无论此类损害是如何造成的，也无论依据何种责任理论，包括合同责任、严格责任或侵权责任（包括疏忽或其他行为），即使已被告知可能发生此类损害，也不例外。


针对库类二进制软件包的豁免
------------------------------------------

BSD 许可证中的第二项条件（涉及二进制再分发）并非沿软件链条逐级适用到底。如果二进制软件包 A 包含 PCRE2，则必须遵守该条件；但如果软件包 B 是包含软件包 A 的软件，则该条件不适用于软件包 B，除非它独立使用 PCRE2。