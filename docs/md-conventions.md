# Markdown の規約

[Google の Markdown スタイルガイド](https://google.github.io/styleguide/docguide/style.html)に従う。ただし、規約にするのは [`rumdl`](https://github.com/rvben/rumdl) で検査できる項目だけである。

## 規約と検査

[`rumdl` の設定](../crates/tools/src/markdown/rumdl.toml)では、ガイドに根拠があるルールと、リンク切れなどの不具合を検出するルールだけを有効にする。

| 規約                                                                                                                               | 根拠                                                                                                                                                                     | 検査                      |
| ---------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------- |
| 見出しは `#` で書く。                                                                                                              | [ATX-style headings](https://google.github.io/styleguide/docguide/style.html#atx-style-headings)                                                                         | `MD003`                   |
| ファイルの先頭に H1 を1つだけ置き、文書の題名にする。                                                                              | [Use a single H1 heading](https://google.github.io/styleguide/docguide/style.html#use-a-single-h1-heading)                                                               | `MD025`、`MD041`          |
| 見出しのレベルを飛ばさない。                                                                                                       | 不具合の検出                                                                                                                                                             | `MD001`                   |
| 同じファイルの中で、見出しの名前を重複させない。                                                                                   | [Use unique, complete names for headings](https://google.github.io/styleguide/docguide/style.html#use-unique-complete-names-for-headings)                                | `MD024`                   |
| コードブロックは、インデントではなくフェンスで囲む。                                                                               | [Use fenced code blocks instead of indented code blocks](https://google.github.io/styleguide/docguide/style.html#use-fenced-code-blocks-instead-of-indented-code-blocks) | `MD046`                   |
| コードブロックに言語名を書く。                                                                                                     | [Declare the language](https://google.github.io/styleguide/docguide/style.html#declare-the-language)                                                                     | `MD040`                   |
| リンクテキストには、リンク先の内容がわかる言葉を使う。URL をそのまま貼らず、「こちら」や「リンク」だけのリンクテキストも使わない。 | [Use informative Markdown link titles](https://google.github.io/styleguide/docguide/style.html#use-informative-markdown-link-titles)                                     | `MD034`、`MD059`          |
| 画像に代替テキストを付ける。                                                                                                       | [Images](https://google.github.io/styleguide/docguide/style.html#images)                                                                                                 | `MD045`                   |
| 行末に空白を残さない。改行のための2つの空白も禁止する。                                                                            | [Trailing whitespace](https://google.github.io/styleguide/docguide/style.html#trailing-whitespace)                                                                       | `MD009`                   |
| 存在しないファイルや見出しにリンクしない。                                                                                         | 不具合の検出                                                                                                                                                             | `MD051`、`MD057`          |
| リンクと画像の構文を正しく書き、リンク先を空にしない。                                                                             | 不具合の検出                                                                                                                                                             | `MD011`、`MD042`、`MD052` |

`.github` フォルダにあるファイルでは、先頭の H1（`MD041`）を検査しない。プルリクエストのテンプレートなど、題名を本文に書かないファイルがあるためである。

## ガイドと異なる点

- 1行の長さは制限しない。ガイドは80文字を目安にしているが、日本語の段落は途中で改行しないためである。
- `../` を含む相対リンクを使ってもよい。ガイドは避けるよう勧めているが、`docs` フォルダの文書から、ほかのフォルダにある設定ファイルなどにリンクするためである。
- HTML は検査しない。ガイドも、大きな表には HTML を使うことを認めている。ただし、HTML の中に書いたリンクは、リンク切れも検査されない。
