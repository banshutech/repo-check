# Rust コーディング規約

「テストコードは除く」と書いた規約は、次のコードを検査しない。

- `#[cfg(test)]` を付けた `mod`、関数、型、`impl` など。`#[cfg(feature = "slow-test")]` のように、下の単語が入った feature を条件にしたものも同じ
- `#[test]` や `#[rstest]` のような、テストの属性を付けた関数
- `tests` と `benches` にあるファイル
- パスのどこかのフォルダ名に `test`、`tests`、`testing`、`bench`、`benches`、`benchmark`、`benchmarks`、`fuzz` のどれかの単語が入ったパッケージ（`crates/test-helper`、`testing/app` など）

<table>
<tr><th>分類</th><th>規約</th><th>内容</th><th>根拠</th></tr>
<tr><th rowspan="14">全般</th><td><a href="#syntax-error"><code>syntax-error</code></a></td><td>ファイルは UTF-8 で保存し、構文エラーのない状態にする。</td><td>独自</td></tr>
<tr><td><a href="#comment"><code>comment</code></a></td><td>コメントを書かず、名前とコードで伝える。書けるのは、<code>unsafe</code> を使う文の直前の <code>// SAFETY:</code>、<code>unsafe</code> な関数などに付ける <code># Safety</code> で始まる文書コメント、clap のヘルプだけ。<code>doc = include_str!("...")</code> でファイルを取り込むのはよい。</td><td>独自</td></tr>
<tr><td><a href="#comment-lint"><code>comment-lint</code></a></td><td><code>missing_docs</code>、<code>clippy::pedantic</code>、<code>rustdoc::all</code> のような、コメントを要求する lint を、コードでも <code>Cargo.toml</code> でも有効にしない。</td><td>独自</td></tr>
<tr><td><a href="#lint-suppression"><code>lint-suppression</code></a></td><td><code>#[allow]</code> などで検査を無効にしない。<code>quote!</code> で生成するコードも同じ。<code>#[automatically_derived]</code> は、<code>quote!</code> や <code>macro_rules!</code> の中でだけ使える。</td><td>独自</td></tr>
<tr><td><a href="#loosened-config"><code>loosened-config</code></a></td><td><code>Cargo.toml</code> と <code>.cargo/config.toml</code> の設定で検査を緩めない。<code>deny.exceptions.toml</code> は置かない。</td><td>独自</td></tr>
<tr><td><a href="#code-outside-rs-file"><code>code-outside-rs-file</code></a></td><td>Rust のコードは <code>.rs</code> ファイルに書く。<code>include!</code> と、<code>Cargo.toml</code> のターゲットには、<code>.rs</code> ファイルを指定する。ビルド時に作られるファイル（<code>OUT_DIR</code> の中か、<code>env!(...)</code> が指すもの）の <code>include!</code> は除く。</td><td>独自</td></tr>
<tr><td><a href="#disabled-code"><code>disabled-code</code></a></td><td><code>#[cfg(false)]</code> や <code>#[cfg(any())]</code> のように、環境を調べなくても偽と決まる条件でコードを残さない。</td><td>独自</td></tr>
<tr><td><a href="#ignored-test"><code>ignored-test</code></a></td><td><code>#[ignore]</code> でテストを無効にしない。<code>cfg_attr</code> で条件を付けても同じ。</td><td>独自</td></tr>
<tr><td><a href="#disabled-tests"><code>disabled-tests</code></a></td><td>テストがあるのに、<code>Cargo.toml</code> の <code>test = false</code>、<code>autolib = false</code>、<code>autobins = false</code>、<code>autotests = false</code> で無効にしない。</td><td>独自</td></tr>
<tr><td><a href="#code-before-main"><code>code-before-main</code></a></td><td><code>main</code> の前後に、コードを自動で実行しない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#global-initialization">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#unstable-feature"><code>unstable-feature</code></a></td><td>Rust の unstable な機能を使わない。stable の rustc が見逃す <code>#![cfg_attr(nightly, feature(...))]</code> も同じ。</td><td><a href="https://google.github.io/styleguide/rustguide.html#unstable-features">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#invisible-character"><code>invisible-character</code></a></td><td>見えない文字を使わない。文字列には、<code>\u{200D}</code> のようなエスケープで書く。文字列の中のタブは <code>\t</code> と書く。全角空白、直前の文字の形を選ぶ異体字セレクタ（絵文字の U+FE0F など）、絵文字をつなぐ U+200D は除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#formatting-other">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#long-line"><code>long-line</code></a></td><td>1行は100文字以内にする。複数行の生文字列の中は数えない。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#indentation-and-line-width">Rust Style Guide</a></td></tr>
<tr><td><a href="#trailing-space"><code>trailing-space</code></a></td><td>行末に空白を残さない。文字列の中も同じ。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#trailing-whitespace">Rust Style Guide</a></td></tr>
<tr><th rowspan="9">インポート</th><td><a href="#glob-import"><code>glob-import</code></a></td><td><code>use</code> で <code>*</code> を使わず、名前を列挙する。<code>mod tests { ... }</code> のようなインラインモジュールの <code>use super::*</code> だけは使える。</td><td><a href="https://google.github.io/styleguide/rustguide.html#glob-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#glob-re-export"><code>glob-re-export</code></a></td><td><code>*</code> で再エクスポートするのは、自分の子モジュールだけにする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#glob-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#nested-import"><code>nested-import</code></a></td><td><code>use</code> の <code>{}</code> の中にパスを書かない。<code>use</code> を <code>{}</code> で始めない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#use-statement">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#unqualified-function"><code>unqualified-function</code></a></td><td>関数はインポートせず、<code>モジュール::関数()</code> と呼び出す。</td><td><a href="https://google.github.io/styleguide/rustguide.html#toplevel-functions">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#full-path"><code>full-path</code></a></td><td>型や関数をフルパスで書かない。型は <code>use</code> して型名だけで書き、関数は、呼び出すときも値として渡すときも <code>モジュール::関数</code> と書く。<code>Error</code> と <code>Result</code> は、<code>io::Error</code> のように書いてもよい。関数のパスは、<code>use</code> したモジュールや同じファイルの <code>mod</code> から始まるなら、長くてもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#type-names">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#trait-import-outside-function"><code>trait-import-outside-function</code></a></td><td>標準ライブラリと anyhow のトレイトのうち、メソッドを呼び出すためのもの（<code>Read</code>、<code>CommandExt</code>、<code>Context</code> など）を1つの関数でしか使わないときは、その関数の中で <code>use</code> する。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-local-trait-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#hidden-item"><code>hidden-item</code></a></td><td>ほかのクレートの非公開の API（<code>__export</code>、<code>__internal</code>、<code>__macro</code>、<code>__private</code>、<code>__rt</code>、<code>_private</code> で始まる名前）を使わない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#doc-hidden">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#imported-variant"><code>imported-variant</code></a></td><td>enum のバリアントは <code>use</code> せず、<code>型::バリアント</code> と書く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/expressions.html#enum-literals">Rust Style Guide</a></td></tr>
<tr><td><a href="#unordered-item"><code>unordered-item</code></a></td><td><code>extern crate</code>、<code>use</code>、<code>mod</code>、その他の順に並べる。<code>extern crate</code> と <code>mod</code> は、それぞれ名前順（rustfmt と同じ順）にする。<code>#[macro_use]</code> を付けたもの、マクロの呼び出し、同じファイルのマクロの <code>use</code> は、どこにあってもよい。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/items.html">Rust Style Guide</a></td></tr>
<tr><th rowspan="5">モジュール</th><td><a href="#code-in-parent-module"><code>code-in-parent-module</code></a></td><td>子モジュールを持つモジュールには、<code>mod 名前;</code> と <code>pub use</code> だけを書く。<code>mod 名前 { ... }</code> は、<code>#[cxx::bridge]</code> のようなマクロが付くときだけ使える。クレートのルートには、<code>extern crate</code>、マクロの呼び出し、<code>main</code> 関数、手続きマクロの関数も書け、関数があるときは <code>use</code> も書ける。テストコードは除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#non-leaf-modules">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#misnamed-file"><code>misnamed-file</code></a></td><td>公開するものが型かトレイト1つだけのファイルには、それと同じ名前を付ける。<code>HttpClient</code> なら <code>http_client.rs</code> か <code>http/client.rs</code> にする。<code>http_client/client_trait.rs</code> のように、フォルダに同じ名前を付けてもよい。テストコード、<code>examples</code>、ビルドスクリプトは除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#userdefined-item">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#prelude-module"><code>prelude-module</code></a></td><td><code>*</code> でまとめて <code>use</code> してもらうための <code>prelude</code> モジュールを作らない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#glob-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#path-attribute"><code>path-attribute</code></a></td><td><code>#[path]</code> でファイルの場所を変えない。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/advice.html#modules">Rust Style Guide</a></td></tr>
<tr><td><a href="#inner-attribute"><code>inner-attribute</code></a></td><td><code>#![...]</code> は、ファイルの先頭にだけ書く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#attributes">Rust Style Guide</a></td></tr>
<tr><th rowspan="7">命名</th><td><a href="#misnamed-constructor"><code>misnamed-constructor</code></a></td><td>コンストラクタの名前は、<code>with_〜</code> ではなく <code>new_with_〜</code> とし、<code>Result</code> を返す <code>new</code> と <code>new_〜</code> には <code>try_</code> を付ける。<code>open</code> のような動詞の名前は使える。</td><td><a href="https://google.github.io/styleguide/rustguide.html#naming-initialization-functions">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#misnamed-accessor"><code>misnamed-accessor</code></a></td><td>フィールドを読み書きするメソッドは、<code>name</code>、<code>name_mut</code>、<code>set_name</code>、<code>take_name</code>、<code>replace_name</code>、<code>with_name</code> のように名付ける。<code>&amp;mut</code> を返す <code>as_〜</code> は <code>as_mut_〜</code> とする。引数がなく、<code>&amp;self</code> から値を返すか <code>&amp;mut self</code> から <code>&amp;mut</code> を返すメソッドの名前は、<code>get_</code> で始めない。ただし、<code>async</code> のものと <code>Result</code> を返すものは <code>get_</code> で始めてもよい。<code>get_mut</code> のような標準ライブラリにある名前は除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#getters-and-setters">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#misnamed-extension-trait"><code>misnamed-extension-trait</code></a></td><td>ほかのクレートの型にメソッドを足すためのトレイトは、名前の末尾を <code>Ext</code> にする。<code>pub</code> や <code>pub(crate)</code> を付けたトレイトは除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#naming-extension-traits">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#one-letter-lifetime"><code>one-letter-lifetime</code></a></td><td>型、トレイト、型エイリアスの定義では、ライフタイムに1文字ではなく意味のわかる名前を付ける。関数と <code>for&lt;...&gt;</code> では、1文字のライフタイムを2つまで使える。</td><td><a href="https://google.github.io/styleguide/rustguide.html#lifetimes">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#one-letter-word"><code>one-letter-word</code></a></td><td>名前に英字1文字の単語を入れない。最後の単語は1文字でもよく、末尾の <code>_mut</code> は単語に数えない。冠詞の <code>a</code> は使える。</td><td><a href="https://rust-lang.github.io/api-guidelines/naming.html#c-case">Rust API Guidelines</a></td></tr>
<tr><td><a href="#misnamed-iterator-type"><code>misnamed-iterator-type</code></a></td><td>公開するイテレータの型の名前は、それを返す公開メソッドの名前で終わらせる。<code>iter()</code> が返す型なら、<code>Iter</code> や <code>NodeIter</code> にする。<code>WalkBuilder</code> の <code>build()</code> のように、ビルダーが作るものは除く。</td><td><a href="https://rust-lang.github.io/api-guidelines/naming.html#c-iter-ty">Rust API Guidelines</a></td></tr>
<tr><td><a href="#misspelled-keyword"><code>misspelled-keyword</code></a></td><td>予約語を名前に使いたいときは、<code>krate</code>、<code>konst</code>、<code>strukt</code>、<code>typ</code> のように綴りを崩さず、<code>crate_</code> のように末尾に <code>_</code> を付ける。<code>r#type</code> のようにも書ける。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/advice.html#names">Rust Style Guide</a></td></tr>
<tr><th rowspan="6">関数</th><td><a href="#borrowed-container"><code>borrowed-container</code></a></td><td><code>&amp;OsString</code> や <code>Option&lt;&amp;String&gt;</code> のようなコンテナへの参照ではなく、<code>&amp;OsStr</code> や <code>Option&lt;&amp;str&gt;</code> のように中身への参照を受け取る。<code>&amp;String</code>、<code>&amp;Vec&lt;T&gt;</code>、<code>&amp;PathBuf</code> は Clippy が検査する。</td><td><a href="https://google.github.io/styleguide/rustguide.html#flexible-references">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#into-parameter"><code>into-parameter</code></a></td><td>アプリケーションの関数は、<code>impl Into&lt;T&gt;</code> や <code>Option&lt;impl Into&lt;T&gt;&gt;</code> ではなく、<code>T</code> や <code>Option&lt;T&gt;</code> を受け取る。</td><td><a href="https://google.github.io/styleguide/rustguide.html#accepting-into">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#cloning-getter"><code>cloning-getter</code></a></td><td>getter は、<code>String</code> や <code>Vec</code> のような、複製に手間のかかるフィールドの参照を返す。複製を返すメソッドの名前は <code>to_</code> で始める。<code>#[wasm_bindgen]</code> のようなマクロが付いた <code>impl</code> は除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#getters-and-setters">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#borrowed-io"><code>borrowed-io</code></a></td><td><code>R: Read</code> や <code>impl Write</code> の引数は、<code>&amp;mut</code> ではなく値で受け取る。<code>R: Read + Clone</code> のように、<code>&amp;mut R</code> にはないトレイトも必要なときは除く。再帰する関数は、値で受け取れないので <code>&amp;mut dyn Write</code> を使う。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-rw-value">Rust API Guidelines</a></td></tr>
<tr><td><a href="#hidden-clone"><code>hidden-clone</code></a></td><td>最初の文で引数を複製する関数と、引数の複製を代入するだけの <code>set_〜</code> は、参照ではなく値を受け取る。複製した後も元の引数を使う関数は除く。</td><td><a href="https://rust-lang.github.io/api-guidelines/flexibility.html#c-caller-control">Rust API Guidelines</a></td></tr>
<tr><td><a href="#free-constructor"><code>free-constructor</code></a></td><td>同じファイルにある型を返す <code>new</code>、<code>new_〜</code>、<code>try_new</code>、<code>try_new_〜</code> は、型の <code>impl</code> の中に書く。テストコードは除く。</td><td><a href="https://rust-lang.github.io/api-guidelines/predictability.html#c-ctor">Rust API Guidelines</a></td></tr>
<tr><th rowspan="11">型</th><td><a href="#unnamed-field"><code>unnamed-field</code></a></td><td>2つ以上の値をまとめるときは、タプルにせず、名前付きのフィールドを持つ構造体にする。構造体、enum のバリアント、型エイリアスが対象。<code>PhantomData</code> は値に数えない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-named-fields">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#manual-derive"><code>manual-derive</code></a></td><td>derive と同じ内容の <code>impl</code> を、手で書かない。構造体のフィールドを順に処理するだけの <code>Clone</code>、<code>Debug</code>、<code>Hash</code>、<code>Ord</code>、<code>PartialEq</code> と、中身が空の <code>Copy</code>、<code>Eq</code> が対象。型引数のある型は除く。<code>Eq</code> は、フィールドが浮動小数点数以外のプリミティブ型だけのときに限る。</td><td><a href="https://google.github.io/styleguide/rustguide.html#derive">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#missing-standard-trait"><code>missing-standard-trait</code></a></td><td>型を作る関数 <code>new</code>（引数なし）、<code>from</code>、<code>from_str</code>、<code>try_from</code> を定義するなら、対応する標準トレイト（<code>Default</code>、<code>From</code>、<code>FromStr</code>、<code>TryFrom</code>）も実装する。Clippy が調べない非公開の型も対象にする。引数に <code>'text</code> のようなライフタイムを付けた <code>from_str</code> は除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#known-traits">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#missing-must-use"><code>missing-must-use</code></a></td><td>イテレータ、Future、Stream の型には、<code>#[must_use]</code> を付ける。使われるまで何も起きず、使い忘れに気づけないため。<code>Drop</code> を実装する型は除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#must-use-on-types">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#method-on-smart-pointer"><code>method-on-smart-pointer</code></a></td><td>スマートポインタ（<code>Deref</code> で、型引数で受け取った型を指す型）には、<code>self</code> のメソッドを定義しない。非公開のメソッドも同じ。中身の型のメソッドを隠してしまうため。</td><td><a href="https://rust-lang.github.io/api-guidelines/predictability.html#c-smart-ptr">Rust API Guidelines</a></td></tr>
<tr><td><a href="#needless-bound"><code>needless-bound</code></a></td><td><code>Clone</code>、<code>Debug</code>、<code>Display</code> などのトレイトの境界は、型の定義ではなく、必要な <code>impl</code> に書く。<code>Drop</code> を実装する型と、<code>Vec</code> や <code>Option</code> のような標準の型以外に渡す型引数は除く。</td><td><a href="https://rust-lang.github.io/api-guidelines/future-proofing.html#c-struct-bounds">Rust API Guidelines</a></td></tr>
<tr><td><a href="#try-into-impl"><code>try-into-impl</code></a></td><td><code>TryInto</code> ではなく <code>TryFrom</code> を実装する。<code>Into</code> は、Clippy の <code>from_over_into</code> が検査する。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-conv-traits">Rust API Guidelines</a></td></tr>
<tr><td><a href="#assert-in-drop"><code>assert-in-drop</code></a></td><td><code>drop</code> の中で <code>assert!</code> や <code>debug_assert!</code> などを使わない。パニックが重なると、プログラムが強制終了するため。<code>const</code> ブロックの中と、テストコードは除く。</td><td><a href="https://rust-lang.github.io/api-guidelines/dependability.html#c-dtor-fail">Rust API Guidelines</a></td></tr>
<tr><td><a href="#empty-debug"><code>empty-debug</code></a></td><td><code>Debug</code> は、必ず何かを出力する。</td><td><a href="https://rust-lang.github.io/api-guidelines/debuggability.html#c-debug-nonempty">Rust API Guidelines</a></td></tr>
<tr><td><a href="#repeated-derive"><code>repeated-derive</code></a></td><td><code>#[derive(...)]</code> は1つにまとめる。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#attributes">Rust Style Guide</a></td></tr>
<tr><td><a href="#empty-struct-braces"><code>empty-struct-braces</code></a></td><td>フィールドのない構造体は、<code>struct Marker;</code> と書く。<code>Serialize</code> か <code>Deserialize</code> を実装する構造体は、<code>{}</code> を付けないと JSON などでの形が変わるので除く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/items.html#structs-and-unions">Rust Style Guide</a></td></tr>
<tr><th rowspan="7">エラー</th><td><a href="#missing-error-copy"><code>missing-error-copy</code></a></td><td>フィールドがすべて <code>Copy</code> のエラー型は、<code>Copy</code> にする。フィールドは、プリミティブ型、標準ライブラリの <code>Duration</code> などの型、同じパッケージの型を調べる。<code>Drop</code> を実装する型と、<code>#[non_exhaustive]</code> の付いた型は除く。</td><td><a href="https://google.github.io/styleguide/rustguide.html#important-traits">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#plain-error-type"><code>plain-error-type</code></a></td><td>エラーは、<code>String</code> や <code>()</code> ではなく専用の型で返す。関数の戻り値、型エイリアス、関連型が対象で、非公開の関数も同じ。ビルドスクリプトと <code>examples</code> では、<code>String</code> を使ってもよい。テストコードと、トレイトを実装する関数の戻り値は除く。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err">Rust API Guidelines</a></td></tr>
<tr><td><a href="#unsendable-error"><code>unsendable-error</code></a></td><td>ライブラリの <code>Box&lt;dyn Error&gt;</code> や <code>Arc&lt;dyn Error&gt;</code> には、<code>Send + Sync</code> を付ける。関数の戻り値、型エイリアス、関連型、エラー型のフィールドが対象で、非公開の関数も同じ。テストコードと、トレイトを実装する関数の戻り値は除く。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err">Rust API Guidelines</a></td></tr>
<tr><td><a href="#misformatted-error-message"><code>misformatted-error-message</code></a></td><td><code>#[error("...")]</code> のメッセージは小文字で始め、末尾に句読点や <code>!</code>、<code>?</code>、<code>:</code> を付けない。<code>Rust</code> や <code>Cargo.toml</code> のような名前で始めるときは、バッククォートで囲む。<code>HTTP</code> や <code>GitHub</code> のように大文字が2つ以上ある語は、そのまま書ける。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err">Rust API Guidelines</a></td></tr>
<tr><td><a href="#missing-error-derive"><code>missing-error-derive</code></a></td><td>エラー型は、<code>Debug</code> を実装し、<code>thiserror::Error</code> を derive する。</td><td>独自</td></tr>
<tr><td><a href="#source-in-error-message"><code>source-in-error-message</code></a></td><td>エラーメッセージに、元のエラー（<code>#[from]</code> か <code>#[source]</code> を付けたフィールドか、<code>source</code> という名前のフィールド）を含めない。エラーを表示する側が、元のエラーも続けて表示するため。元のエラーだけを表示するなら、<code>#[error(transparent)]</code> を使う。</td><td>独自</td></tr>
<tr><td><a href="#anyhow-in-library"><code>anyhow-in-library</code></a></td><td>ライブラリでは anyhow を使わず、呼び出し側が原因を区別できるエラー型を返す。テストコードは除く。</td><td>独自</td></tr>
<tr><th rowspan="8">式</th><td><a href="#tuple-index"><code>tuple-index</code></a></td><td>タプルの要素は <code>.1</code> で読まず、<code>let (a, b) = ...</code> で名前を付ける。<code>.0</code> は、フィールドが1つの構造体と区別できないため、検査しない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-named-fields">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#untyped-let"><code>untyped-let</code></a></td><td><code>parse</code>、<code>collect</code>、<code>into</code>、<code>sum</code>、<code>serde_json::from_str</code> のように、戻り値の型を呼び出し側が決める関数の結果には、変数に型を書く。<code>if let</code>、<code>match</code>、<code>let ... else</code> で受けるときと、<code>map_err</code> などにクロージャを渡すときは、<code>parse::&lt;u8&gt;()</code> のように書いてもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#type-inference">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#index-after-check"><code>index-after-check</code></a></td><td><code>if</code> や <code>while</code> で、空でないことを調べてから <code>[0]</code> を使ったり、<code>contains_key</code> で調べてから <code>[key]</code> を使ったりせず、<code>let Some(...)</code> で取り出す。空なら <code>return</code>、<code>break</code>、<code>continue</code> で抜けたあとも同じ。</td><td><a href="https://google.github.io/styleguide/rustguide.html#dont-check-then-unwrap">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#chain-in-for-header"><code>chain-in-for-header</code></a></td><td><code>for</code> の行に書けるイテレータの変換は、クロージャのないもの1つ（<code>.enumerate()</code> など）までにする。それ以上は、先に変数へ代入する。</td><td><a href="https://google.github.io/styleguide/rustguide.html#combinator-chains">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#replace-on-literal"><code>replace-on-literal</code></a></td><td>文字列リテラルへの値の埋め込みには、<code>replace</code> ではなく <code>format!</code> を使う。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-format-or-write">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#borrowed-comparison"><code>borrowed-comparison</code></a></td><td>比較では <code>&amp;</code> を付けず、反対側に <code>*</code> を付ける。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/expressions.html#binary-operations">Rust Style Guide</a></td></tr>
<tr><td><a href="#unparenthesized-range"><code>unparenthesized-range</code></a></td><td>範囲の端が計算式のときは、括弧で囲む。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/expressions.html#ranges">Rust Style Guide</a></td></tr>
<tr><td><a href="#weak-memory-ordering"><code>weak-memory-ordering</code></a></td><td>アトミック変数のメモリオーダーは、<code>SeqCst</code> にする。</td><td>独自</td></tr>
<tr><th rowspan="3">マクロ</th><td><a href="#misnamed-macro"><code>misnamed-macro</code></a></td><td>マクロは snake_case、derive マクロは PascalCase で名付ける。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/advice.html#names">Rust Style Guide</a></td></tr>
<tr><td><a href="#macro-rules-without-braces"><code>macro-rules-without-braces</code></a></td><td><code>macro_rules!</code> は <code>{}</code> で囲む。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/items.html#macro_rules">Rust Style Guide</a></td></tr>
<tr><td><a href="#macro-without-visibility"><code>macro-without-visibility</code></a></td><td>型を定義する公開マクロは、属性と可視性も受け取る。</td><td><a href="https://rust-lang.github.io/api-guidelines/macros.html#c-macro-attr">Rust API Guidelines</a></td></tr>
<tr><th rowspan="8">Cargo.toml</th><td><a href="#misformatted-manifest"><code>misformatted-manifest</code></a></td><td><code>Cargo.toml</code> を、Rust Style Guide の書き方にそろえる。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/cargo.html#formatting-conventions">Rust Style Guide</a></td></tr>
<tr><td><a href="#unordered-manifest"><code>unordered-manifest</code></a></td><td><code>[package]</code> を先頭に置き、キーは名前順に並べる。<code>[package]</code> では、<code>name</code> と <code>version</code> を最初に、<code>description</code> を最後に書く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/cargo.html#formatting-conventions">Rust Style Guide</a></td></tr>
<tr><td><a href="#invalid-manifest-metadata"><code>invalid-manifest-metadata</code></a></td><td><code>authors</code> は <code>名前 &lt;メールアドレス&gt;</code> と書く。メーリングリストは <code>&lt;メールアドレス&gt;</code> だけでもよい。<code>homepage</code> は <code>repository</code> や <code>documentation</code> と違う URL、<code>license</code> は SPDX の形式で書く。<code>description</code> は、パッケージ名で始めず、1行目を1文にし、1行を80文字以内にする。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/cargo.html#metadata-conventions">Rust Style Guide</a>、<a href="https://doc.rust-lang.org/cargo/reference/manifest.html#the-homepage-field">Cargo Book</a></td></tr>
<tr><td><a href="#rust-in-package-name"><code>rust-in-package-name</code></a></td><td>パッケージ名に <code>rs</code> や <code>rust</code> を付けない。</td><td><a href="https://rust-lang.github.io/api-guidelines/naming.html#c-case">Rust API Guidelines</a></td></tr>
<tr><td><a href="#old-edition"><code>old-edition</code></a></td><td><code>edition</code> は 2024 にする。</td><td>独自</td></tr>
<tr><td><a href="#missing-workspace-lints"><code>missing-workspace-lints</code></a></td><td>ワークスペースに lint の設定があるなら、すべてのパッケージで継承する。</td><td>独自</td></tr>
<tr><td><a href="#unshared-dependency"><code>unshared-dependency</code></a></td><td>依存の <code>version</code> がパッケージごとに違うときは、ワークスペースにまとめる。ワークスペースに書いた依存は、必ず継承する。</td><td>独自</td></tr>
<tr><td><a href="#unlisted-package"><code>unlisted-package</code></a></td><td>パッケージは、ワークスペースの <code>members</code> か <code>exclude</code> に書く。<code>path</code> の依存として自動で入るパッケージは、書かなくてもよい。</td><td>独自</td></tr>
</table>

例の中の `// file:` と `# file:` は、ファイルの区切りを表す。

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

### comment

コメントを書かず、名前とコードで伝える。書けるのは、`unsafe` を使う文の直前の `// SAFETY:`、`unsafe` な関数などに付ける `# Safety` で始まる文書コメント、clap のヘルプだけ。`doc = include_str!("...")` でファイルを取り込むのはよい。

悪い例:

```rust
use std::f64::consts::PI;

/// 半径から面積を求める。
pub fn area(radius: f64) -> f64 {
    // 円周率を掛ける
    radius * radius * PI
}
```

良い例:

```rust
use std::f64::consts::PI;

pub fn circle_area(radius: f64) -> f64 {
    radius * radius * PI
}

#[derive(clap::Parser)]
pub struct Options {
    /// 待ち受けるポート
    port: u16,
}

pub fn first(bytes: &[u8; 4]) -> u8 {
    // SAFETY: `bytes` には、必ず4バイトある。
    unsafe { *bytes.get_unchecked(0) }
}
```

### comment-lint

`missing_docs`、`clippy::pedantic`、`rustdoc::all` のような、コメントを要求する lint を、コードでも `Cargo.toml` でも有効にしない。

悪い例:

```rust
#![warn(missing_docs)]

use std::f64::consts::PI;

pub fn area(radius: f64) -> f64 {
    radius * radius * PI
}
```

良い例:

```rust
use std::f64::consts::PI;

pub fn area(radius: f64) -> f64 {
    radius * radius * PI
}
```

### lint-suppression

`#[allow]` などで検査を無効にしない。`quote!` で生成するコードも同じ。`#[automatically_derived]` は、`quote!` や `macro_rules!` の中でだけ使える。

悪い例:

```rust
#[allow(dead_code)]
fn unused() {}
```

良い例:

```rust
pub fn used() {}
```

### loosened-config

`Cargo.toml` と `.cargo/config.toml` の設定で検査を緩めない。`deny.exceptions.toml` は置かない。

次の設定が対象になる。

- `Cargo.toml` の `[lints]` と `[workspace.lints]` の `allow`
- `Cargo.toml` の `[package.metadata.cargo-machete]` と `[workspace.metadata.cargo-machete]` の `ignored`。パッケージ名とライブラリ名が違う依存が未使用と間違われるときは、代わりに `renamed = { rustls-webpki = "webpki" }` のように書く。
- `.cargo/config.toml` の `[alias]` の `clippy`、`deny`、`fmt`、`machete`
- `.cargo/config.toml` の `[env]` の、`CLIPPY_` で始まる名前
- `.cargo/config.toml` の `[build]` と `[target.名前]` の `rustflags` の、`-A`、`--allow`、`--cap-lints`、`--force-warn`、`@ファイル`
- `.cargo/config.toml` の `include`。読み込まれるファイルを検査できないため。
- `deny.exceptions.toml` と `.deny.exceptions.toml`

悪い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2024"

[lints.clippy]
unwrap_used = "allow"
```

良い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2024"

[lints.clippy]
unwrap_used = "deny"
```

### code-outside-rs-file

Rust のコードは `.rs` ファイルに書く。`include!` と、`Cargo.toml` のターゲットには、`.rs` ファイルを指定する。ビルド時に作られるファイル（`OUT_DIR` の中か、`env!(...)` が指すもの）の `include!` は除く。

悪い例:

```rust
include!("tables.in");
```

良い例:

```rust
mod tables;
```

### disabled-code

`#[cfg(false)]` や `#[cfg(any())]` のように、環境を調べなくても偽と決まる条件でコードを残さない。

悪い例:

```rust
#[cfg(false)]
fn old_area(side: f64) -> f64 {
    side * side
}
```

良い例:

```rust
fn area(width: f64, height: f64) -> f64 {
    width * height
}
```

### ignored-test

`#[ignore]` でテストを無効にしない。`cfg_attr` で条件を付けても同じ。

悪い例:

```rust
#[test]
#[ignore]
fn adds() {
    assert_eq!(1 + 1, 2);
}
```

良い例:

```rust
#[test]
fn adds() {
    assert_eq!(1 + 1, 2);
}
```

### disabled-tests

テストがあるのに、`Cargo.toml` の `test = false`、`autolib = false`、`autobins = false`、`autotests = false` で無効にしない。

悪い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2024"

[lib]
test = false
# file: src/lib.rs
#[test]
fn adds() {
    assert_eq!(1 + 1, 2);
}
```

良い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2024"
# file: src/lib.rs
#[test]
fn adds() {
    assert_eq!(1 + 1, 2);
}
```

### code-before-main

`main` の前後に、コードを自動で実行しない。

悪い例:

```rust
#[ctor::ctor]
fn start() {}
```

良い例:

```rust
fn start() {}

fn main() {
    start();
}
```

### unstable-feature

Rust の unstable な機能を使わない。stable の rustc が見逃す `#![cfg_attr(nightly, feature(...))]` も同じ。

悪い例:

```rust
#![feature(never_type)]

pub fn stop() -> ! {
    loop {}
}
```

良い例:

```rust
pub fn stop() -> ! {
    loop {}
}
```

### invisible-character

見えない文字を使わない。文字列には、`\u{200D}` のようなエスケープで書く。文字列の中のタブは `\t` と書く。全角空白、直前の文字の形を選ぶ異体字セレクタ（絵文字の U+FE0F など）、絵文字をつなぐ U+200D は除く。

悪い例:

```rust
const JOINED: &str = "a‍b";
```

良い例:

```rust
const JOINED: &str = "a\u{200D}b";
```

### long-line

1行は100文字以内にする。複数行の生文字列の中は数えない。

悪い例:

```rust
pub const MESSAGE: &str = "1行が長いと、横に動かさないと読めません。画面を分けて並べたときも、途中で切れてしまいます。だから、100文字を超える前に折り返します。読む人のためです。";
```

良い例:

```rust
pub const MESSAGE: &str = "1行が長いと、横に動かさないと読めません。\
    画面を分けて並べたときも、途中で切れてしまいます。";
```

### trailing-space

行末に空白を残さない。文字列の中も同じ。

悪い例:

```rust
pub const TEXT: &str = "a 
b";
```

良い例:

```rust
pub const TEXT: &str = "a\x20
b";
```

## インポート

### glob-import

`use` で `*` を使わず、名前を列挙する。`mod tests { ... }` のようなインラインモジュールの `use super::*` だけは使える。

悪い例:

```rust
use std::collections::*;
```

良い例:

```rust
use std::collections::HashMap;
```

### glob-re-export

`*` で再エクスポートするのは、自分の子モジュールだけにする。

悪い例:

```rust
pub use std::collections::*;
```

良い例:

```rust
pub use shapes::*;
pub use std::collections::HashMap;

mod shapes;
```

### nested-import

`use` の `{}` の中にパスを書かない。`use` を `{}` で始めない。

悪い例:

```rust
use std::{collections::HashMap, fmt};
```

良い例:

```rust
use std::collections::HashMap;
use std::fmt;
```

### unqualified-function

関数はインポートせず、`モジュール::関数()` と呼び出す。

悪い例:

```rust
use std::mem::take;

pub fn reset(count: &mut u32) -> u32 {
    take(count)
}
```

良い例:

```rust
use std::mem;

pub fn reset(count: &mut u32) -> u32 {
    mem::take(count)
}
```

### full-path

型や関数をフルパスで書かない。型は `use` して型名だけで書き、関数は、呼び出すときも値として渡すときも `モジュール::関数` と書く。`Error` と `Result` は、`io::Error` のように書いてもよい。関数のパスは、`use` したモジュールや同じファイルの `mod` から始まるなら、長くてもよい。

悪い例:

```rust
pub fn names() -> std::collections::BTreeSet<String> {
    std::collections::BTreeSet::new()
}
```

良い例:

```rust
use std::collections::BTreeSet;

pub fn names() -> BTreeSet<String> {
    BTreeSet::new()
}
```

### trait-import-outside-function

標準ライブラリと anyhow のトレイトのうち、メソッドを呼び出すためのもの（`Read`、`CommandExt`、`Context` など）を1つの関数でしか使わないときは、その関数の中で `use` する。

悪い例:

```rust
use std::fs::File;
use std::io;
use std::io::Read;

pub fn load(file: &mut File, text: &mut String) -> io::Result<usize> {
    file.read_to_string(text)
}
```

良い例:

```rust
use std::fs::File;
use std::io;

pub fn load(file: &mut File, text: &mut String) -> io::Result<usize> {
    use std::io::Read;

    file.read_to_string(text)
}
```

### hidden-item

ほかのクレートの非公開の API（`__export`、`__internal`、`__macro`、`__private`、`__rt`、`_private` で始まる名前）を使わない。

悪い例:

```rust
use serde::__private::from_utf8_lossy;
```

良い例:

```rust
use serde::Serialize;
```

### imported-variant

enum のバリアントは `use` せず、`型::バリアント` と書く。

悪い例:

```rust
use std::cmp::Ordering;
use std::cmp::Ordering::Less;

pub const FIRST: Ordering = Less;
```

良い例:

```rust
use std::cmp::Ordering;

pub const FIRST: Ordering = Ordering::Less;
```

### unordered-item

`extern crate`、`use`、`mod`、その他の順に並べる。`extern crate` と `mod` は、それぞれ名前順（rustfmt と同じ順）にする。`#[macro_use]` を付けたもの、マクロの呼び出し、同じファイルのマクロの `use` は、どこにあってもよい。

悪い例:

```rust
mod shapes;

const LIMIT: usize = 3;

pub use shapes::Circle;
```

良い例:

```rust
pub use limit::LIMIT;
pub use shapes::Circle;

mod limit;
mod shapes;
```

## モジュール

### code-in-parent-module

子モジュールを持つモジュールには、`mod 名前;` と `pub use` だけを書く。`mod 名前 { ... }` は、`#[cxx::bridge]` のようなマクロが付くときだけ使える。クレートのルートには、`extern crate`、マクロの呼び出し、`main` 関数、手続きマクロの関数も書け、関数があるときは `use` も書ける。テストコードは除く。

悪い例:

```rust
// file: src/shapes.rs
pub use circle::Circle;

mod circle;

pub fn diameter(circle: &Circle) -> f64 {
    circle.radius * 2.0
}
```

良い例:

```rust
// file: src/shapes.rs
pub use area::circle_area;
pub use circle::Circle;

mod area;
mod circle;
```

### misnamed-file

公開するものが型かトレイト1つだけのファイルには、それと同じ名前を付ける。`HttpClient` なら `http_client.rs` か `http/client.rs` にする。`http_client/client_trait.rs` のように、フォルダに同じ名前を付けてもよい。テストコード、`examples`、ビルドスクリプトは除く。

悪い例:

```rust
// file: src/round.rs
pub struct Circle;
```

良い例:

```rust
// file: src/circle.rs
pub struct Circle;
```

### prelude-module

`*` でまとめて `use` してもらうための `prelude` モジュールを作らない。

悪い例:

```rust
pub mod prelude;
```

良い例:

```rust
pub mod shapes;
```

### path-attribute

`#[path]` でファイルの場所を変えない。

悪い例:

```rust
#[path = "windows_clock.rs"]
mod clock;
```

良い例:

```rust
mod windows_clock;
```

### inner-attribute

`#![...]` は、ファイルの先頭にだけ書く。

悪い例:

```rust
pub fn one() -> u8 {
    #![inline]
    1
}
```

良い例:

```rust
#[inline]
pub fn one() -> u8 {
    1
}
```

## 命名

### misnamed-constructor

コンストラクタの名前は、`with_〜` ではなく `new_with_〜` とし、`Result` を返す `new` と `new_〜` には `try_` を付ける。`open` のような動詞の名前は使える。

悪い例:

```rust
impl Port {
    pub fn new(text: &str) -> Result<Self, ParseIntError> {
        text.parse().map(Self)
    }

    pub fn with_number(number: u16) -> Self {
        Self(number)
    }
}
```

良い例:

```rust
impl Port {
    pub fn try_new(text: &str) -> Result<Self, ParseIntError> {
        text.parse().map(Self)
    }

    pub fn new_with_number(number: u16) -> Self {
        Self(number)
    }
}
```

### misnamed-accessor

フィールドを読み書きするメソッドは、`name`、`name_mut`、`set_name`、`take_name`、`replace_name`、`with_name` のように名付ける。`&mut` を返す `as_〜` は `as_mut_〜` とする。引数がなく、`&self` から値を返すか `&mut self` から `&mut` を返すメソッドの名前は、`get_` で始めない。ただし、`async` のものと `Result` を返すものは `get_` で始めてもよい。`get_mut` のような標準ライブラリにある名前は除く。

悪い例:

```rust
impl Player {
    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn score(&mut self) -> &mut u32 {
        &mut self.score
    }

    pub fn clear_item(&mut self) -> Option<Item> {
        self.item.take()
    }

    pub fn change_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn as_scores(&mut self) -> &mut [u32] {
        &mut self.scores
    }
}
```

良い例:

```rust
impl Player {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn score_mut(&mut self) -> &mut u32 {
        &mut self.score
    }

    pub fn take_item(&mut self) -> Option<Item> {
        self.item.take()
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn as_mut_scores(&mut self) -> &mut [u32] {
        &mut self.scores
    }
}
```

### misnamed-extension-trait

ほかのクレートの型にメソッドを足すためのトレイトは、名前の末尾を `Ext` にする。`pub` や `pub(crate)` を付けたトレイトは除く。

悪い例:

```rust
trait Shout {
    fn shout(&self) -> String;
}

impl Shout for str {
    fn shout(&self) -> String {
        self.to_uppercase()
    }
}
```

良い例:

```rust
trait ShoutExt {
    fn shout(&self) -> String;
}

impl ShoutExt for str {
    fn shout(&self) -> String {
        self.to_uppercase()
    }
}
```

### one-letter-lifetime

型、トレイト、型エイリアスの定義では、ライフタイムに1文字ではなく意味のわかる名前を付ける。関数と `for<...>` では、1文字のライフタイムを2つまで使える。

悪い例:

```rust
pub struct Parser<'a> {
    text: &'a str,
}
```

良い例:

```rust
pub struct Parser<'text> {
    text: &'text str,
}
```

### one-letter-word

名前に英字1文字の単語を入れない。最後の単語は1文字でもよく、末尾の `_mut` は単語に数えない。冠詞の `a` は使える。

悪い例:

```rust
pub const X_MIN: u32 = 1;
```

良い例:

```rust
pub const MIN_X: u32 = 1;
```

### misnamed-iterator-type

公開するイテレータの型の名前は、それを返す公開メソッドの名前で終わらせる。`iter()` が返す型なら、`Iter` や `NodeIter` にする。`WalkBuilder` の `build()` のように、ビルダーが作るものは除く。

悪い例:

```rust
#[must_use]
pub struct Walker;

impl Iterator for Walker {
    type Item = Node;
}

impl Tree {
    pub fn nodes(&self) -> Walker {
        Walker
    }
}
```

良い例:

```rust
#[must_use]
pub struct Nodes;

impl Iterator for Nodes {
    type Item = Node;
}

impl Tree {
    pub fn nodes(&self) -> Nodes {
        Nodes
    }
}
```

### misspelled-keyword

予約語を名前に使いたいときは、`krate`、`konst`、`strukt`、`typ` のように綴りを崩さず、`crate_` のように末尾に `_` を付ける。`r#type` のようにも書ける。

悪い例:

```rust
pub fn load(krate: &Crate) {}
```

良い例:

```rust
pub fn load(crate_: &Crate) {}
```

## 関数

### borrowed-container

`&OsString` や `Option<&String>` のようなコンテナへの参照ではなく、`&OsStr` や `Option<&str>` のように中身への参照を受け取る。`&String`、`&Vec<T>`、`&PathBuf` は Clippy が検査する。

悪い例:

```rust
pub fn greet(name: Option<&String>) {}
```

良い例:

```rust
pub fn greet(name: Option<&str>) {}
```

### into-parameter

アプリケーションの関数は、`impl Into<T>` や `Option<impl Into<T>>` ではなく、`T` や `Option<T>` を受け取る。

悪い例:

```rust
// file: src/main.rs
fn greet(name: impl Into<String>) {}

fn main() {
    greet("Ferris");
}
```

良い例:

```rust
// file: src/main.rs
fn greet(name: String) {}

fn main() {
    greet("Ferris".into());
}
```

### cloning-getter

getter は、`String` や `Vec` のような、複製に手間のかかるフィールドの参照を返す。複製を返すメソッドの名前は `to_` で始める。`#[wasm_bindgen]` のようなマクロが付いた `impl` は除く。

悪い例:

```rust
impl Player {
    pub fn name(&self) -> String {
        self.name.clone()
    }
}
```

良い例:

```rust
impl Player {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn to_name(&self) -> String {
        self.name.clone()
    }
}
```

### borrowed-io

`R: Read` や `impl Write` の引数は、`&mut` ではなく値で受け取る。`R: Read + Clone` のように、`&mut R` にはないトレイトも必要なときは除く。再帰する関数は、値で受け取れないので `&mut dyn Write` を使う。

悪い例:

```rust
use std::io::Read;

pub fn load<R: Read>(reader: &mut R) {}
```

良い例:

```rust
use std::io::Read;

pub fn load<R: Read>(reader: R) {}

pub fn load_nested(reader: &mut dyn Read, depth: u32) {
    if depth > 0 {
        load_nested(reader, depth - 1);
    }
}
```

### hidden-clone

最初の文で引数を複製する関数と、引数の複製を代入するだけの `set_〜` は、参照ではなく値を受け取る。複製した後も元の引数を使う関数は除く。

悪い例:

```rust
pub fn sorted(names: &List) -> List {
    let mut names = names.clone();
    names.sort();
    names
}
```

良い例:

```rust
pub fn sorted(mut names: List) -> List {
    names.sort();
    names
}
```

### free-constructor

同じファイルにある型を返す `new`、`new_〜`、`try_new`、`try_new_〜` は、型の `impl` の中に書く。テストコードは除く。

悪い例:

```rust
pub struct Server {
    port: u16,
}

pub fn new_server(port: u16) -> Server {
    Server { port }
}
```

良い例:

```rust
pub struct Server {
    port: u16,
}

impl Server {
    pub fn new(port: u16) -> Self {
        Self { port }
    }
}
```

## 型

### unnamed-field

2つ以上の値をまとめるときは、タプルにせず、名前付きのフィールドを持つ構造体にする。構造体、enum のバリアント、型エイリアスが対象。`PhantomData` は値に数えない。

悪い例:

```rust
pub struct Range(u32, u32);

pub enum Command {
    Move(i32, i32),
}

pub struct Port {
    pins: (u8, u8),
}
```

良い例:

```rust
pub struct Range {
    start: u32,
    end: u32,
}

pub enum Command {
    Move { right: i32, down: i32 },
}

pub struct Port {
    input_pin: u8,
    output_pin: u8,
}

pub struct Meters(f64);
```

### manual-derive

derive と同じ内容の `impl` を、手で書かない。構造体のフィールドを順に処理するだけの `Clone`、`Debug`、`Hash`、`Ord`、`PartialEq` と、中身が空の `Copy`、`Eq` が対象。型引数のある型は除く。`Eq` は、フィールドが浮動小数点数以外のプリミティブ型だけのときに限る。

悪い例:

```rust
pub struct Version {
    major: u32,
    minor: u32,
}

impl Clone for Version {
    fn clone(&self) -> Self {
        Self {
            major: self.major,
            minor: self.minor,
        }
    }
}
```

良い例:

```rust
#[derive(Clone)]
pub struct Version {
    major: u32,
    minor: u32,
}
```

### missing-standard-trait

型を作る関数 `new`（引数なし）、`from`、`from_str`、`try_from` を定義するなら、対応する標準トレイト（`Default`、`From`、`FromStr`、`TryFrom`）も実装する。Clippy が調べない非公開の型も対象にする。引数に `'text` のようなライフタイムを付けた `from_str` は除く。

悪い例:

```rust
#[derive(Clone, Copy)]
pub struct Meters(f64);

impl Meters {
    pub fn from(value: f64) -> Self {
        Self(value)
    }
}
```

良い例:

```rust
#[derive(Clone, Copy)]
pub struct Meters(f64);

impl From<f64> for Meters {
    fn from(value: f64) -> Self {
        Self(value)
    }
}
```

### missing-must-use

イテレータ、Future、Stream の型には、`#[must_use]` を付ける。使われるまで何も起きず、使い忘れに気づけないため。`Drop` を実装する型は除く。

悪い例:

```rust
pub struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}
```

良い例:

```rust
#[must_use]
pub struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}
```

### method-on-smart-pointer

スマートポインタ（`Deref` で、型引数で受け取った型を指す型）には、`self` のメソッドを定義しない。非公開のメソッドも同じ。中身の型のメソッドを隠してしまうため。

悪い例:

```rust
use std::ops::Deref;

pub struct Shared<T> {
    value: Box<T>,
    count: usize,
}

impl<T> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> Shared<T> {
    pub fn count(&self) -> usize {
        self.count
    }
}
```

良い例:

```rust
use std::ops::Deref;

pub struct Shared<T> {
    value: Box<T>,
    count: usize,
}

impl<T> Deref for Shared<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> Shared<T> {
    pub fn count(this: &Self) -> usize {
        this.count
    }
}
```

### needless-bound

`Clone`、`Debug`、`Display` などのトレイトの境界は、型の定義ではなく、必要な `impl` に書く。`Drop` を実装する型と、`Vec` や `Option` のような標準の型以外に渡す型引数は除く。

悪い例:

```rust
pub struct Wrapper<T: Clone> {
    value: T,
}
```

良い例:

```rust
pub struct Wrapper<T> {
    value: T,
}

impl<T: Clone> Wrapper<T> {}
```

### try-into-impl

`TryInto` ではなく `TryFrom` を実装する。`Into` は、Clippy の `from_over_into` が検査する。

悪い例:

```rust
use std::num::TryFromIntError;

pub struct Level(u16);

impl TryInto<u8> for Level {
    type Error = TryFromIntError;

    fn try_into(self) -> Result<u8, TryFromIntError> {
        u8::try_from(self.0)
    }
}
```

良い例:

```rust
use std::num::TryFromIntError;

pub struct Level(u16);

impl TryFrom<Level> for u8 {
    type Error = TryFromIntError;

    fn try_from(level: Level) -> Result<Self, TryFromIntError> {
        Self::try_from(level.0)
    }
}
```

### assert-in-drop

`drop` の中で `assert!` や `debug_assert!` などを使わない。パニックが重なると、プログラムが強制終了するため。`const` ブロックの中と、テストコードは除く。

悪い例:

```rust
impl Drop for File {
    fn drop(&mut self) {
        assert!(self.is_saved, "the file is not saved");
    }
}
```

良い例:

```rust
impl Drop for File {
    fn drop(&mut self) {
        if !self.is_saved {
            log::warn!("the file is not saved");
        }
    }
}
```

### empty-debug

`Debug` は、必ず何かを出力する。

悪い例:

```rust
use std::fmt::{self, Debug, Formatter};

impl Debug for Key {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}
```

良い例:

```rust
use std::fmt::{self, Debug, Formatter};

impl Debug for Key {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("Key(..)")
    }
}
```

### repeated-derive

`#[derive(...)]` は1つにまとめる。

悪い例:

```rust
#[derive(Clone)]
#[repr(C)]
#[derive(Debug)]
pub struct Circle {
    radius: f64,
}
```

良い例:

```rust
#[derive(Clone, Debug)]
#[repr(C)]
pub struct Circle {
    radius: f64,
}
```

### empty-struct-braces

フィールドのない構造体は、`struct Marker;` と書く。`Serialize` か `Deserialize` を実装する構造体は、`{}` を付けないと JSON などでの形が変わるので除く。

悪い例:

```rust
pub struct Marker {}
```

良い例:

```rust
pub struct Marker;

#[derive(Serialize)]
pub struct EmptyBody {}
```

## エラー

ここでの「エラー型」は、名前が `Error` で終わる型と、`Error` を実装する型を指す。テストコードの型は含まない。

### missing-error-copy

フィールドがすべて `Copy` のエラー型は、`Copy` にする。フィールドは、プリミティブ型、標準ライブラリの `Duration` などの型、同じパッケージの型を調べる。`Drop` を実装する型と、`#[non_exhaustive]` の付いた型は除く。

悪い例:

```rust
#[derive(Debug, thiserror::Error)]
#[error("the port is {port}")]
pub struct PortError {
    port: u16,
}
```

良い例:

```rust
#[derive(Clone, Copy, Debug, thiserror::Error)]
#[error("the port is {port}")]
pub struct PortError {
    port: u16,
}
```

### plain-error-type

エラーは、`String` や `()` ではなく専用の型で返す。関数の戻り値、型エイリアス、関連型が対象で、非公開の関数も同じ。ビルドスクリプトと `examples` では、`String` を使ってもよい。テストコードと、トレイトを実装する関数の戻り値は除く。

悪い例:

```rust
pub fn port(text: &str) -> Result<u16, String> {
    text.parse().map_err(|_| format!("`{text}` is not a port"))
}
```

良い例:

```rust
#[derive(Debug, thiserror::Error)]
#[error("`{text}` is not a port")]
pub struct PortError {
    text: String,
}

pub fn port(text: &str) -> Result<u16, PortError> {
    text.parse().map_err(|_| PortError {
        text: text.to_owned(),
    })
}
```

### unsendable-error

ライブラリの `Box<dyn Error>` や `Arc<dyn Error>` には、`Send + Sync` を付ける。関数の戻り値、型エイリアス、関連型、エラー型のフィールドが対象で、非公開の関数も同じ。テストコードと、トレイトを実装する関数の戻り値は除く。

悪い例:

```rust
use std::error::Error;

pub fn port(text: &str) -> Result<u16, Box<dyn Error>> {
    Ok(text.parse()?)
}
```

良い例:

```rust
use std::error::Error;

pub fn port(text: &str) -> Result<u16, Box<dyn Error + Send + Sync>> {
    Ok(text.parse()?)
}
```

### misformatted-error-message

`#[error("...")]` のメッセージは小文字で始め、末尾に句読点や `!`、`?`、`:` を付けない。`Rust` や `Cargo.toml` のような名前で始めるときは、バッククォートで囲む。`HTTP` や `GitHub` のように大文字が2つ以上ある語は、そのまま書ける。

悪い例:

```rust
#[derive(Clone, Copy, Debug, thiserror::Error)]
#[error("The file is empty.")]
pub struct EmptyError;
```

良い例:

```rust
#[derive(Clone, Copy, Debug, thiserror::Error)]
#[error("the file is empty")]
pub struct EmptyError;
```

### missing-error-derive

エラー型は、`Debug` を実装し、`thiserror::Error` を derive する。

悪い例:

```rust
pub enum ConfigError {
    Missing(String),
}
```

良い例:

```rust
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("`{0}` is missing")]
    Missing(String),
}
```

### source-in-error-message

エラーメッセージに、元のエラー（`#[from]` か `#[source]` を付けたフィールドか、`source` という名前のフィールド）を含めない。エラーを表示する側が、元のエラーも続けて表示するため。元のエラーだけを表示するなら、`#[error(transparent)]` を使う。

悪い例:

```rust
use std::io;

#[derive(Debug, thiserror::Error)]
#[error("cannot read {path}: {source}")]
pub struct ReadError {
    path: String,
    source: io::Error,
}
```

良い例:

```rust
use std::io;

#[derive(Debug, thiserror::Error)]
#[error("cannot read {path}")]
pub struct ReadError {
    path: String,
    source: io::Error,
}
```

### anyhow-in-library

ライブラリでは anyhow を使わず、呼び出し側が原因を区別できるエラー型を返す。テストコードは除く。

悪い例:

```rust
pub fn port(text: &str) -> anyhow::Result<u16> {
    Ok(text.parse()?)
}
```

良い例:

```rust
use std::num::ParseIntError;

pub fn port(text: &str) -> Result<u16, ParseIntError> {
    text.parse()
}
```

## 式

### tuple-index

タプルの要素は `.1` で読まず、`let (a, b) = ...` で名前を付ける。`.0` は、フィールドが1つの構造体と区別できないため、検査しない。

悪い例:

```rust
pub fn width(size: (u32, u32)) -> u32 {
    size.1
}
```

良い例:

```rust
pub fn width(size: (u32, u32)) -> u32 {
    let (_, width) = size;
    width
}
```

### untyped-let

`parse`、`collect`、`into`、`sum`、`serde_json::from_str` のように、戻り値の型を呼び出し側が決める関数の結果には、変数に型を書く。`if let`、`match`、`let ... else` で受けるときと、`map_err` などにクロージャを渡すときは、`parse::<u8>()` のように書いてもよい。

悪い例:

```rust
pub fn show(text: &str) {
    let words = text.split(' ').collect::<Vec<&str>>();
    println!("{words:?}");
}
```

良い例:

```rust
pub fn show(text: &str) {
    let words: Vec<&str> = text.split(' ').collect();
    println!("{words:?}");
}
```

### index-after-check

`if` や `while` で、空でないことを調べてから `[0]` を使ったり、`contains_key` で調べてから `[key]` を使ったりせず、`let Some(...)` で取り出す。空なら `return`、`break`、`continue` で抜けたあとも同じ。

悪い例:

```rust
pub fn first(items: &[u32]) -> u32 {
    if !items.is_empty() {
        return items[0];
    }
    0
}
```

良い例:

```rust
pub fn first(items: &[u32]) -> u32 {
    if let Some(first) = items.first() {
        return *first;
    }
    0
}
```

### chain-in-for-header

`for` の行に書けるイテレータの変換は、クロージャのないもの1つ（`.enumerate()` など）までにする。それ以上は、先に変数へ代入する。

悪い例:

```rust
pub fn show(names: &[&str]) {
    for name in names.iter().filter(|name| !name.is_empty()) {
        println!("{name}");
    }
}
```

良い例:

```rust
pub fn show(names: &[&str]) {
    let written = names.iter().filter(|name| !name.is_empty());
    for name in written {
        println!("{name}");
    }
}
```

### replace-on-literal

文字列リテラルへの値の埋め込みには、`replace` ではなく `format!` を使う。

悪い例:

```rust
pub fn greeting(name: &str) -> String {
    "hello, NAME".replace("NAME", name)
}
```

良い例:

```rust
pub fn greeting(name: &str) -> String {
    format!("hello, {name}")
}
```

### borrowed-comparison

比較では `&` を付けず、反対側に `*` を付ける。

悪い例:

```rust
pub fn is_same(first: &u32, second: u32) -> bool {
    first == &second
}
```

良い例:

```rust
pub fn is_same(first: &u32, second: u32) -> bool {
    *first == second
}
```

### unparenthesized-range

範囲の端が計算式のときは、括弧で囲む。

悪い例:

```rust
pub fn body(text: &[u8], end: usize) -> &[u8] {
    &text[1..end - 1]
}
```

良い例:

```rust
pub fn body(text: &[u8], end: usize) -> &[u8] {
    &text[1..(end - 1)]
}
```

### weak-memory-ordering

アトミック変数のメモリオーダーは、`SeqCst` にする。

悪い例:

```rust
use std::sync::atomic::{AtomicBool, Ordering};

pub fn finish(done: &AtomicBool) {
    done.store(true, Ordering::Release);
}
```

良い例:

```rust
use std::sync::atomic::{AtomicBool, Ordering};

pub fn finish(done: &AtomicBool) {
    done.store(true, Ordering::SeqCst);
}
```

## マクロ

### misnamed-macro

マクロは snake_case、derive マクロは PascalCase で名付ける。

悪い例:

```rust
macro_rules! makePair {
    ($value:expr) => {
        ($value, $value)
    };
}
```

良い例:

```rust
macro_rules! make_pair {
    ($value:expr) => {
        ($value, $value)
    };
}
```

### macro-rules-without-braces

`macro_rules!` は `{}` で囲む。

悪い例:

```rust
macro_rules! one (
    () => { 1 };
);
```

良い例:

```rust
macro_rules! one {
    () => {
        1
    };
}
```

### macro-without-visibility

型を定義する公開マクロは、属性と可視性も受け取る。

悪い例:

```rust
#[macro_export]
macro_rules! define_id {
    ($name:ident) => {
        pub struct $name(u32);
    };
}
```

良い例:

```rust
#[macro_export]
macro_rules! define_id {
    ($(#[$meta:meta])* $vis:vis $name:ident) => {
        $(#[$meta])*
        $vis struct $name(u32);
    };
}
```

## Cargo.toml

### misformatted-manifest

`Cargo.toml` を、Rust Style Guide の書き方にそろえる。

次のことを調べる。

- `[...]` の前にだけ、空行を1行入れる。
- キーは字下げせず、不要な引用符を付けない。`=` の前後に空白を1つずつ入れる。行末に空白を残さない。
- 1行は100文字以内にする。値が URL だけの行と、`[...]` の行は除く。
- 1行に収まる配列と、`[dependencies.名前]` のような依存のテーブルは、1行で書く。コメントのあるものは除く。
- 収まらない配列は、要素を4文字下げて1行に1つずつ書き、末尾に `,` を付ける。
- `{ ... }` のテーブルは、途中で改行しない。
- 改行を含む文字列は、`\n` ではなく `"""` で書く。

悪い例:

```toml
# file: Cargo.toml
[package]
name="app"

  edition = "2024"
[dependencies]
serde = "1"
```

良い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2024"

[dependencies]
serde = "1"
```

### unordered-manifest

`[package]` を先頭に置き、キーは名前順に並べる。`[package]` では、`name` と `version` を最初に、`description` を最後に書く。

悪い例:

```toml
# file: Cargo.toml
[dependencies]
serde = "1"
log = "0.4"

[package]
edition = "2024"
name = "app"
```

良い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2024"

[dependencies]
log = "0.4"
serde = "1"
```

### invalid-manifest-metadata

`authors` は `名前 <メールアドレス>` と書く。メーリングリストは `<メールアドレス>` だけでもよい。`homepage` は `repository` や `documentation` と違う URL、`license` は SPDX の形式で書く。`description` は、パッケージ名で始めず、1行目を1文にし、1行を80文字以内にする。

悪い例:

```toml
# file: Cargo.toml
[package]
name = "app"
authors = ["ferris@example.com"]
edition = "2024"
homepage = "example.com"
license = "MIT License"
description = "app is a tool"
```

良い例:

```toml
# file: Cargo.toml
[package]
name = "app"
authors = ["Ferris <ferris@example.com>"]
edition = "2024"
homepage = "https://example.com/"
license = "MIT"
description = "Counts words"
```

### rust-in-package-name

パッケージ名に `rs` や `rust` を付けない。

悪い例:

```toml
# file: Cargo.toml
[package]
name = "json-rs"
edition = "2024"
```

良い例:

```toml
# file: Cargo.toml
[package]
name = "json"
edition = "2024"
```

### old-edition

`edition` は 2024 にする。

悪い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2021"
```

良い例:

```toml
# file: Cargo.toml
[package]
name = "app"
edition = "2024"
```

### missing-workspace-lints

ワークスペースに lint の設定があるなら、すべてのパッケージで継承する。

悪い例:

```toml
# file: Cargo.toml
[workspace]
members = ["app"]

[workspace.lints.rust]
unsafe_code = "forbid"
# file: app/Cargo.toml
[package]
name = "app"
edition = "2024"
```

良い例:

```toml
# file: Cargo.toml
[workspace]
members = ["app"]

[workspace.lints.rust]
unsafe_code = "forbid"
# file: app/Cargo.toml
[package]
name = "app"
edition = "2024"

[lints]
workspace = true
```

### unshared-dependency

依存の `version` がパッケージごとに違うときは、ワークスペースにまとめる。ワークスペースに書いた依存は、必ず継承する。

悪い例:

```toml
# file: Cargo.toml
[workspace]
members = ["app", "tool"]
# file: app/Cargo.toml
[package]
name = "app"
edition = "2024"

[dependencies]
serde = "1.0.150"
# file: tool/Cargo.toml
[package]
name = "tool"
edition = "2024"

[dependencies]
serde = "1.0.200"
```

良い例:

```toml
# file: Cargo.toml
[workspace]
members = ["app", "tool"]

[workspace.dependencies]
serde = "1.0.200"
# file: app/Cargo.toml
[package]
name = "app"
edition = "2024"

[dependencies]
serde.workspace = true
# file: tool/Cargo.toml
[package]
name = "tool"
edition = "2024"

[dependencies]
serde.workspace = true
```

### unlisted-package

パッケージは、ワークスペースの `members` か `exclude` に書く。`path` の依存として自動で入るパッケージは、書かなくてもよい。

悪い例:

```toml
# file: Cargo.toml
[workspace]
members = ["app"]
# file: app/Cargo.toml
[package]
name = "app"
edition = "2024"
# file: tool/Cargo.toml
[package]
name = "tool"
edition = "2024"
```

良い例:

```toml
# file: Cargo.toml
[workspace]
members = ["app", "tool"]
# file: app/Cargo.toml
[package]
name = "app"
edition = "2024"
# file: tool/Cargo.toml
[package]
name = "tool"
edition = "2024"
```
