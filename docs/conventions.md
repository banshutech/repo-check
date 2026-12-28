# Rust コーディング規約

<table>
<tr><th>分類</th><th>規約</th><th>内容</th><th>根拠</th></tr>
<tr><th rowspan="1">全般</th><td><a href="#syntax-error"><code>syntax-error</code></a></td><td>ファイルは UTF-8 で保存し、構文エラーのない状態にする。</td><td>独自</td></tr>
</table>

## 全般

### syntax-error

ファイルは UTF-8 で保存し、構文エラーのない状態にする。

悪い例:

```rust
fn main( {}
```

良い例:

```rust
fn main() {}
```
