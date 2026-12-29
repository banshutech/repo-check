# Rust コーディング規約

「テストコードは対象外とする」と書かれた規約では、次のコードを検査しない。

- `#[cfg(test)]` を付けた `mod`、関数、型、`impl` などのアイテム
- `#[cfg(feature = "slow-test")]` のように、テスト用の feature を条件にしたアイテム
- `#[test]` や `#[rstest]` のような、テスト用の属性を付けた関数
- `tests` フォルダと `benches` フォルダにあるファイル
- `crates/test-helper` や `testing/app` のように、テスト用のフォルダにあるパッケージ

feature とフォルダは、名前に `test`、`tests`、`testing`、`bench`、`benches`、`benchmark`、`benchmarks`、`fuzz` のいずれかの単語が含まれる場合に、テスト用とみなす。

<table>
<tr><th>分類</th><th>規約</th><th>内容</th><th>根拠</th></tr>
<tr><th rowspan="14">全般</th><td><a href="#syntax-error"><code>syntax-error</code></a></td><td>ファイルは UTF-8 で保存し、構文エラーを残さない。</td><td>独自</td></tr>
<tr><td><a href="#comment"><code>comment</code></a></td><td>コメントは書かず、名前とコードで意図を伝える。例外として書けるのは、<code>unsafe</code> を使う文の直前に置く <code>// SAFETY:</code>、<code>unsafe</code> な関数などに付ける <code># Safety</code> で始まるドキュメントコメント、clap がヘルプとして表示するドキュメントコメントだけである。<code>doc = include_str!("...")</code> 属性でファイルを取り込んでもよい。</td><td>独自</td></tr>
<tr><td><a href="#comment-lint"><code>comment-lint</code></a></td><td><code>missing_docs</code>、<code>clippy::pedantic</code>、<code>rustdoc::all</code> のような、コメントを要求する lint は、ソースコードと <code>Cargo.toml</code> のどちらでも有効にしない。</td><td>独自</td></tr>
<tr><td><a href="#lint-suppression"><code>lint-suppression</code></a></td><td><code>#[allow]</code> などの属性で検査を無効化しない。<code>quote!</code> で生成するコードでも、検査の無効化は禁止する。<code>#[automatically_derived]</code> は、<code>quote!</code> や <code>macro_rules!</code> の中でのみ使える。</td><td>独自</td></tr>
<tr><td><a href="#loosened-config"><code>loosened-config</code></a></td><td><code>Cargo.toml</code> や <code>.cargo/config.toml</code> の設定で検査を緩めない。<code>deny.exceptions.toml</code> は作成しない。</td><td>独自</td></tr>
<tr><td><a href="#code-outside-rs-file"><code>code-outside-rs-file</code></a></td><td>Rust のコードは <code>.rs</code> ファイルに書く。<code>include!</code> で読み込むファイルと、<code>Cargo.toml</code> でターゲットに指定するファイルも <code>.rs</code> ファイルにする。ただし、ビルド時に生成されるファイル（<code>OUT_DIR</code> にあるファイルか、<code>env!(...)</code> でパスを指定するファイル）を <code>include!</code> で読み込む場合は対象外とする。</td><td>独自</td></tr>
<tr><td><a href="#disabled-code"><code>disabled-code</code></a></td><td><code>#[cfg(false)]</code> や <code>#[cfg(any())]</code> のように、どの環境でも偽になる条件を付けてコードを残さない。</td><td>独自</td></tr>
<tr><td><a href="#ignored-test"><code>ignored-test</code></a></td><td><code>#[ignore]</code> でテストを無効化しない。<code>cfg_attr</code> で条件を付けた <code>#[ignore]</code> も禁止する。</td><td>独自</td></tr>
<tr><td><a href="#disabled-tests"><code>disabled-tests</code></a></td><td>テストを含むターゲットを、<code>Cargo.toml</code> の <code>test = false</code>、<code>autolib = false</code>、<code>autobins = false</code>、<code>autotests = false</code> でテストの対象から外さない。</td><td>独自</td></tr>
<tr><td><a href="#code-before-main"><code>code-before-main</code></a></td><td><code>main</code> の前後に自動で実行されるコードを書かない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#global-initialization">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#unstable-feature"><code>unstable-feature</code></a></td><td>Rust の unstable な機能を使わない。stable の rustc がエラーにしない <code>#![cfg_attr(nightly, feature(...))]</code> も禁止する。</td><td><a href="https://google.github.io/styleguide/rustguide.html#unstable-features">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#invisible-character"><code>invisible-character</code></a></td><td>見えない文字をソースコードに直接書かない。文字列リテラルに必要な場合は、<code>\u{200D}</code> のようにエスケープする。タブは <code>\t</code> と書く。ただし、全角空白、直前の文字の字形を指定する異体字セレクタ（絵文字に付く U+FE0F など）、絵文字同士をつなぐ U+200D は、直接書いてもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#formatting-other">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#long-line"><code>long-line</code></a></td><td>1行は100文字以内にする。複数行にわたる生文字列リテラルの中身は、文字数に含めない。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#indentation-and-line-width">Rust Style Guide</a></td></tr>
<tr><td><a href="#trailing-space"><code>trailing-space</code></a></td><td>行末に空白を残さない。文字列リテラルの中にある行末も対象とする。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#trailing-whitespace">Rust Style Guide</a></td></tr>
<tr><th rowspan="9">インポート</th><td><a href="#glob-import"><code>glob-import</code></a></td><td><code>use</code> で <code>*</code> を使わず、インポートする名前を列挙する。ただし、<code>mod tests { ... }</code> のようなインラインモジュールでは、<code>use super::*</code> を使ってもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#glob-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#glob-re-export"><code>glob-re-export</code></a></td><td><code>*</code> による再エクスポートは、自分の子モジュールに対してのみ使う。</td><td><a href="https://google.github.io/styleguide/rustguide.html#glob-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#nested-import"><code>nested-import</code></a></td><td><code>use</code> の <code>{}</code> の中には名前だけを書き、<code>collections::HashMap</code> のようなパスを書かない。また、<code>use</code> を <code>{}</code> で始めない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#use-statement">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#unqualified-function"><code>unqualified-function</code></a></td><td>関数を直接インポートせず、モジュールをインポートして <code>モジュール::関数()</code> の形で呼び出す。</td><td><a href="https://google.github.io/styleguide/rustguide.html#toplevel-functions">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#full-path"><code>full-path</code></a></td><td>型や関数をフルパスで書かない。型は <code>use</code> でインポートし、型名だけで書く。ただし、<code>Error</code> と <code>Result</code> は <code>io::Error</code> のようにモジュール名を付けてもよい。関数は、呼び出す場合も値として渡す場合も <code>モジュール::関数</code> の形で書く。<code>use</code> でインポートしたモジュールか、同じファイルで宣言した <code>mod</code> から始まるパスであれば、<code>モジュール::子モジュール::関数</code> のように長くなってもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#type-names">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#trait-import-outside-function"><code>trait-import-outside-function</code></a></td><td>標準ライブラリと anyhow のトレイトのうち、メソッドを呼び出すためにインポートするトレイト（<code>Read</code>、<code>CommandExt</code>、<code>Context</code> など）は、使う関数が1つだけであれば、その関数の中で <code>use</code> する。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-local-trait-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#hidden-item"><code>hidden-item</code></a></td><td>ほかのクレートの非公開 API（名前が <code>__export</code>、<code>__internal</code>、<code>__macro</code>、<code>__private</code>、<code>__rt</code>、<code>_private</code> のいずれかで始まる API）を使わない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#doc-hidden">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#imported-variant"><code>imported-variant</code></a></td><td>enum のバリアントは <code>use</code> でインポートせず、<code>型::バリアント</code> と書く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/expressions.html#enum-literals">Rust Style Guide</a></td></tr>
<tr><td><a href="#unordered-item"><code>unordered-item</code></a></td><td>アイテムは、<code>extern crate</code>、<code>use</code>、<code>mod</code>、その他の順に並べる。<code>extern crate</code> 同士と <code>mod</code> 同士は、rustfmt と同じ名前順に並べる。ただし、<code>#[macro_use]</code> を付けた <code>extern crate</code> と <code>mod</code>、マクロの呼び出し、同じファイルで定義したマクロの <code>use</code> は、どの位置に書いてもよい。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/items.html">Rust Style Guide</a></td></tr>
<tr><th rowspan="5">モジュール</th><td><a href="#code-in-parent-module"><code>code-in-parent-module</code></a></td><td>子モジュールを持つモジュールには、<code>mod 名前;</code> と <code>pub use</code> だけを書く。<code>mod 名前 { ... }</code> は、<code>#[cxx::bridge]</code> のようなマクロを付ける場合にのみ使える。クレートルートには、<code>extern crate</code>、マクロの呼び出し、<code>main</code> 関数、手続きマクロの関数も書ける。クレートルートに <code>main</code> 関数か手続きマクロの関数がある場合は、<code>pub</code> のない <code>use</code> も書ける。テストコードは対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#non-leaf-modules">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#misnamed-file"><code>misnamed-file</code></a></td><td>公開するアイテムが1つだけで、それが型かトレイトであるファイルには、そのアイテムと同じ名前を付ける。たとえば、<code>HttpClient</code> を公開するファイルは <code>http_client.rs</code> か <code>http/client.rs</code> にする。<code>http_client/client_trait.rs</code> のように、ファイルの代わりにフォルダへ同じ名前を付けてもよい。テストコード、<code>examples</code>、ビルドスクリプトは対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#userdefined-item">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#prelude-module"><code>prelude-module</code></a></td><td><code>*</code> でまとめてインポートさせるための <code>prelude</code> モジュールを作らない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#glob-imports">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#path-attribute"><code>path-attribute</code></a></td><td><code>#[path]</code> でモジュールのファイルパスを変更しない。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/advice.html#modules">Rust Style Guide</a></td></tr>
<tr><td><a href="#inner-attribute"><code>inner-attribute</code></a></td><td><code>#![...]</code> はファイルの先頭にのみ書く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#attributes">Rust Style Guide</a></td></tr>
<tr><th rowspan="7">命名</th><td><a href="#misnamed-constructor"><code>misnamed-constructor</code></a></td><td>コンストラクタには、<code>with_〜</code> ではなく <code>new_with_〜</code> という名前を付ける。<code>Result</code> を返す <code>new</code> と <code>new_〜</code> は、先頭に <code>try_</code> を付けて <code>try_new</code> と <code>try_new_〜</code> にする。<code>open</code> のような動詞の名前は使ってもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#naming-initialization-functions">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#misnamed-accessor"><code>misnamed-accessor</code></a></td><td>フィールドを読み書きするメソッドには、操作に応じて <code>name</code>、<code>name_mut</code>、<code>set_name</code>、<code>take_name</code>、<code>replace_name</code>、<code>with_name</code> のような名前を付ける。<code>&amp;mut</code> を返す <code>as_〜</code> は <code>as_mut_〜</code> にする。<code>&amp;self</code> から値を返すメソッドと、<code>&amp;mut self</code> から <code>&amp;mut</code> を返すメソッドは、<code>self</code> 以外に引数がなければ、名前を <code>get_</code> で始めない。ただし、<code>async</code> メソッドと <code>Result</code> を返すメソッドの名前は、<code>get_</code> で始めてもよい。<code>get_mut</code> のように標準ライブラリにある名前は対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#getters-and-setters">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#misnamed-extension-trait"><code>misnamed-extension-trait</code></a></td><td>ほかのクレートの型にメソッドを追加するトレイトには、<code>Ext</code> で終わる名前を付ける。<code>pub</code> や <code>pub(crate)</code> を付けたトレイトは対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#naming-extension-traits">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#one-letter-lifetime"><code>one-letter-lifetime</code></a></td><td>型、トレイト、型エイリアスの定義では、ライフタイムに1文字の名前を使わず、意味のわかる名前を付ける。関数と <code>for&lt;...&gt;</code> では、1文字のライフタイムを2つまで使ってもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#lifetimes">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#one-letter-word"><code>one-letter-word</code></a></td><td>名前に英字1文字の単語を含めない。ただし、最後の単語と冠詞の <code>a</code> は1文字でもよい。末尾の <code>_mut</code> は単語として数えない。</td><td><a href="https://rust-lang.github.io/api-guidelines/naming.html#c-case">Rust API Guidelines</a></td></tr>
<tr><td><a href="#misnamed-iterator-type"><code>misnamed-iterator-type</code></a></td><td>公開するイテレータの型名は、そのイテレータを返す公開メソッドの名前で終わらせる。たとえば、<code>iter()</code> が返す型の名前は <code>Iter</code> や <code>NodeIter</code> にする。<code>WalkBuilder</code> の <code>build()</code> のように、ビルダーのメソッドが返す型は対象外とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/naming.html#c-iter-ty">Rust API Guidelines</a></td></tr>
<tr><td><a href="#misspelled-keyword"><code>misspelled-keyword</code></a></td><td>予約語を名前に使う場合は、<code>krate</code>、<code>konst</code>、<code>strukt</code>、<code>typ</code> のように綴りを変えず、<code>crate_</code> のように末尾に <code>_</code> を付ける。<code>r#type</code> のような raw identifier を使ってもよい。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/advice.html#names">Rust Style Guide</a></td></tr>
<tr><th rowspan="6">関数</th><td><a href="#borrowed-container"><code>borrowed-container</code></a></td><td>引数の型には、<code>&amp;OsString</code> や <code>Option&lt;&amp;String&gt;</code> のようなコンテナへの参照ではなく、<code>&amp;OsStr</code> や <code>Option&lt;&amp;str&gt;</code> のような中身への参照を使う。<code>&amp;String</code>、<code>&amp;Vec&lt;T&gt;</code>、<code>&amp;PathBuf</code> は Clippy が検査する。</td><td><a href="https://google.github.io/styleguide/rustguide.html#flexible-references">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#into-parameter"><code>into-parameter</code></a></td><td>アプリケーションの関数の引数には、<code>impl Into&lt;T&gt;</code> や <code>Option&lt;impl Into&lt;T&gt;&gt;</code> ではなく、変換後の型である <code>T</code> や <code>Option&lt;T&gt;</code> を使う。</td><td><a href="https://google.github.io/styleguide/rustguide.html#accepting-into">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#cloning-getter"><code>cloning-getter</code></a></td><td><code>String</code> や <code>Vec</code> のようにクローンのコストが高いフィールドの getter は、クローンではなく参照を返す。クローンを返すメソッドには、<code>to_</code> で始まる名前を付ける。<code>#[wasm_bindgen]</code> のようなマクロを付けた <code>impl</code> は対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#getters-and-setters">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#borrowed-io"><code>borrowed-io</code></a></td><td><code>R: Read</code> や <code>impl Write</code> のようなジェネリックな引数は、<code>&amp;mut</code> を付けずに値で受け取る。ただし、<code>R: Read + Clone</code> のように、<code>&amp;mut R</code> が実装しないトレイトも必要な場合は対象外とする。再帰する関数では値で受け取れないため、<code>&amp;mut dyn Write</code> を使う。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-rw-value">Rust API Guidelines</a></td></tr>
<tr><td><a href="#hidden-clone"><code>hidden-clone</code></a></td><td>関数の最初の文で引数をクローンする場合は、その引数を参照ではなく値で受け取る。引数のクローンを代入するだけの <code>set_〜</code> でも、引数を値で受け取る。ただし、クローンした後に元の引数も使う関数は対象外とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/flexibility.html#c-caller-control">Rust API Guidelines</a></td></tr>
<tr><td><a href="#free-constructor"><code>free-constructor</code></a></td><td><code>new</code>、<code>new_〜</code>、<code>try_new</code>、<code>try_new_〜</code> という名前で、同じファイルで定義した型を返す関数は、その型の <code>impl</code> の中に書く。テストコードは対象外とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/predictability.html#c-ctor">Rust API Guidelines</a></td></tr>
<tr><th rowspan="11">型</th><td><a href="#unnamed-field"><code>unnamed-field</code></a></td><td>2つ以上の値をまとめる場合は、タプルではなく名前付きフィールドを使う。構造体、enum のバリアント、型エイリアスを対象とする。<code>PhantomData</code> は値として数えない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-named-fields">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#manual-derive"><code>manual-derive</code></a></td><td>derive で生成できる <code>impl</code> を手で書かない。構造体の各フィールドを順に処理するだけの <code>Clone</code>、<code>Debug</code>、<code>Hash</code>、<code>Ord</code>、<code>PartialEq</code> の <code>impl</code> と、中身が空の <code>Copy</code>、<code>Eq</code> の <code>impl</code> を対象とする。ただし、<code>Eq</code> は、すべてのフィールドが浮動小数点数以外のプリミティブ型である場合に限る。型引数を持つ型は対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#derive">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#missing-standard-trait"><code>missing-standard-trait</code></a></td><td>型の値を作る関数 <code>new</code>（引数なし）、<code>from</code>、<code>from_str</code>、<code>try_from</code> を定義する場合は、対応する標準トレイト（それぞれ <code>Default</code>、<code>From</code>、<code>FromStr</code>、<code>TryFrom</code>）も実装する。Clippy が検査しない非公開の型も対象とする。ただし、引数の参照に <code>'text</code> のようなライフタイムを付けた <code>from_str</code> は対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#known-traits">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#missing-must-use"><code>missing-must-use</code></a></td><td>イテレータ、Future、Stream の型には <code>#[must_use]</code> を付ける。これらの型は使われるまで何も処理しないため、<code>#[must_use]</code> がないと使い忘れに気づけない。<code>Drop</code> を実装する型は対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#must-use-on-types">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#method-on-smart-pointer"><code>method-on-smart-pointer</code></a></td><td>スマートポインタ（<code>Deref</code> の <code>Target</code> が型引数である型）には、<code>self</code> を受け取るメソッドを定義しない。スマートポインタのメソッドが、参照先の型にある同名のメソッドを隠してしまうためである。非公開のメソッドも対象とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/predictability.html#c-smart-ptr">Rust API Guidelines</a></td></tr>
<tr><td><a href="#needless-bound"><code>needless-bound</code></a></td><td><code>Clone</code>、<code>Debug</code>、<code>Display</code> などのトレイト境界は、型の定義ではなく、その境界が必要な <code>impl</code> に書く。<code>Drop</code> を実装する型は対象外とする。また、ほかの型（<code>Vec</code> や <code>Option</code> などの標準ライブラリの型を除く）に渡す型引数も対象外とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/future-proofing.html#c-struct-bounds">Rust API Guidelines</a></td></tr>
<tr><td><a href="#try-into-impl"><code>try-into-impl</code></a></td><td><code>TryInto</code> ではなく <code>TryFrom</code> を実装する。<code>Into</code> の実装は、Clippy の <code>from_over_into</code> が検査する。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-conv-traits">Rust API Guidelines</a></td></tr>
<tr><td><a href="#assert-in-drop"><code>assert-in-drop</code></a></td><td><code>drop</code> の中で <code>assert!</code> や <code>debug_assert!</code> などのマクロを使わない。パニックの処理中に <code>drop</code> が再びパニックすると、プログラムが強制終了するためである。<code>const</code> ブロックの中とテストコードは対象外とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/dependability.html#c-dtor-fail">Rust API Guidelines</a></td></tr>
<tr><td><a href="#empty-debug"><code>empty-debug</code></a></td><td><code>Debug</code> の実装では、必ず何かを出力する。</td><td><a href="https://rust-lang.github.io/api-guidelines/debuggability.html#c-debug-nonempty">Rust API Guidelines</a></td></tr>
<tr><td><a href="#repeated-derive"><code>repeated-derive</code></a></td><td>1つの型に付ける <code>#[derive(...)]</code> は、1つにまとめる。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/#attributes">Rust Style Guide</a></td></tr>
<tr><td><a href="#empty-struct-braces"><code>empty-struct-braces</code></a></td><td>フィールドのない構造体は、<code>{}</code> を付けずに <code>struct Marker;</code> と書く。ただし、<code>Serialize</code> か <code>Deserialize</code> を実装する構造体は、<code>{}</code> を外すと JSON などでの表現が変わるため、対象外とする。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/items.html#structs-and-unions">Rust Style Guide</a></td></tr>
<tr><th rowspan="7">エラー</th><td><a href="#missing-error-copy"><code>missing-error-copy</code></a></td><td>すべてのフィールドが <code>Copy</code> であるエラー型には、<code>Copy</code> を実装する。フィールドの型は、プリミティブ型、標準ライブラリの <code>Duration</code> などの型、同じパッケージの型について、<code>Copy</code> かどうかを検査する。<code>Drop</code> を実装する型と <code>#[non_exhaustive]</code> を付けた型は対象外とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#important-traits">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#plain-error-type"><code>plain-error-type</code></a></td><td>エラーは、<code>String</code> や <code>()</code> ではなく専用のエラー型で返す。関数の戻り値、型エイリアス、関連型を対象とし、非公開の関数も検査する。ただし、ビルドスクリプトと <code>examples</code> では <code>String</code> を使ってもよい。テストコードと、トレイトの <code>impl</code> にある関数の戻り値は対象外とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err">Rust API Guidelines</a></td></tr>
<tr><td><a href="#unsendable-error"><code>unsendable-error</code></a></td><td>ライブラリで使う <code>Box&lt;dyn Error&gt;</code> や <code>Arc&lt;dyn Error&gt;</code> には、<code>Send + Sync</code> を付ける。関数の戻り値、型エイリアス、関連型、エラー型のフィールドを対象とし、非公開の関数も検査する。テストコードと、トレイトの <code>impl</code> にある関数の戻り値は対象外とする。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err">Rust API Guidelines</a></td></tr>
<tr><td><a href="#misformatted-error-message"><code>misformatted-error-message</code></a></td><td><code>#[error("...")]</code> のメッセージは小文字で始め、末尾に句読点、<code>!</code>、<code>?</code>、<code>:</code> を付けない。<code>Rust</code> や <code>Cargo.toml</code> のような名前で始める場合は、名前をバッククォートで囲む。ただし、<code>HTTP</code> や <code>GitHub</code> のように大文字を2つ以上含む語は、バッククォートで囲まなくてもよい。</td><td><a href="https://rust-lang.github.io/api-guidelines/interoperability.html#c-good-err">Rust API Guidelines</a></td></tr>
<tr><td><a href="#missing-error-derive"><code>missing-error-derive</code></a></td><td>エラー型には <code>Debug</code> を実装し、<code>thiserror::Error</code> を derive する。</td><td>独自</td></tr>
<tr><td><a href="#source-in-error-message"><code>source-in-error-message</code></a></td><td>エラーメッセージに、元のエラー（<code>#[from]</code> か <code>#[source]</code> を付けたフィールド、または <code>source</code> という名前のフィールド）を含めない。エラーを表示する側が元のエラーも続けて表示するため、含めると内容が重複する。元のエラーのメッセージだけを表示する場合は、<code>#[error(transparent)]</code> を使う。</td><td>独自</td></tr>
<tr><td><a href="#anyhow-in-library"><code>anyhow-in-library</code></a></td><td>ライブラリでは anyhow を使わず、呼び出し側がエラーの原因を区別できる型を返す。テストコードは対象外とする。</td><td>独自</td></tr>
<tr><th rowspan="8">式</th><td><a href="#tuple-index"><code>tuple-index</code></a></td><td>タプルの要素は、<code>.1</code> のように番号で参照せず、<code>let (a, b) = ...</code> で分解して名前を付ける。ただし、<code>.0</code> はフィールドが1つのタプル構造体と区別できないため、検査しない。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-named-fields">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#untyped-let"><code>untyped-let</code></a></td><td><code>parse</code>、<code>collect</code>、<code>into</code>、<code>sum</code>、<code>serde_json::from_str</code> のように、戻り値の型を呼び出し側が決める関数の結果を変数に代入する場合は、変数に型注釈を書く。ただし、結果を <code>if let</code>、<code>match</code>、<code>let ... else</code> で受ける場合と、<code>map_err</code> などにクロージャを渡す場合は、<code>parse::&lt;u8&gt;()</code> のように関数側で型を指定してもよい。</td><td><a href="https://google.github.io/styleguide/rustguide.html#type-inference">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#index-after-check"><code>index-after-check</code></a></td><td>空でないことを確認してから <code>[0]</code> で参照したり、<code>contains_key</code> で確認してから <code>[key]</code> で参照したりせず、<code>let Some(...)</code> で要素を取り出す。<code>if</code> や <code>while</code> の中での参照に加えて、空の場合に <code>return</code>、<code>break</code>、<code>continue</code> で抜けた後の参照も対象とする。</td><td><a href="https://google.github.io/styleguide/rustguide.html#dont-check-then-unwrap">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#chain-in-for-header"><code>chain-in-for-header</code></a></td><td><code>for</code> の行に書けるイテレータアダプタは、<code>.enumerate()</code> のようにクロージャを取らないアダプタ1つまでとする。それ以外の場合は、組み立てたイテレータを先に変数へ代入する。</td><td><a href="https://google.github.io/styleguide/rustguide.html#combinator-chains">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#replace-on-literal"><code>replace-on-literal</code></a></td><td>文字列リテラルに値を埋め込む場合は、<code>replace</code> ではなく <code>format!</code> を使う。</td><td><a href="https://google.github.io/styleguide/rustguide.html#prefer-format-or-write">Google Rust Style Guide</a></td></tr>
<tr><td><a href="#borrowed-comparison"><code>borrowed-comparison</code></a></td><td>参照と値を比較する場合は、値に <code>&amp;</code> を付けず、参照に <code>*</code> を付ける。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/expressions.html#binary-operations">Rust Style Guide</a></td></tr>
<tr><td><a href="#unparenthesized-range"><code>unparenthesized-range</code></a></td><td>範囲の端に計算式を書く場合は、その式を括弧で囲む。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/expressions.html#ranges">Rust Style Guide</a></td></tr>
<tr><td><a href="#weak-memory-ordering"><code>weak-memory-ordering</code></a></td><td>アトミック変数のメモリオーダリングには <code>SeqCst</code> を使う。</td><td>独自</td></tr>
<tr><th rowspan="3">マクロ</th><td><a href="#misnamed-macro"><code>misnamed-macro</code></a></td><td>マクロの名前は snake_case、derive マクロの名前は PascalCase にする。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/advice.html#names">Rust Style Guide</a></td></tr>
<tr><td><a href="#macro-rules-without-braces"><code>macro-rules-without-braces</code></a></td><td><code>macro_rules!</code> の定義は <code>{}</code> で囲む。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/items.html#macro_rules">Rust Style Guide</a></td></tr>
<tr><td><a href="#macro-without-visibility"><code>macro-without-visibility</code></a></td><td>型を定義する公開マクロは、その型に付ける属性と可視性も引数で受け取る。</td><td><a href="https://rust-lang.github.io/api-guidelines/macros.html#c-macro-attr">Rust API Guidelines</a></td></tr>
<tr><th rowspan="8">Cargo.toml</th><td><a href="#misformatted-manifest"><code>misformatted-manifest</code></a></td><td><code>Cargo.toml</code> は、Rust Style Guide の書式に従って書く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/cargo.html#formatting-conventions">Rust Style Guide</a></td></tr>
<tr><td><a href="#unordered-manifest"><code>unordered-manifest</code></a></td><td><code>[package]</code> をファイルの先頭に置き、キーを名前順に並べる。ただし、<code>[package]</code> では <code>name</code> と <code>version</code> を最初に、<code>description</code> を最後に書く。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/cargo.html#formatting-conventions">Rust Style Guide</a></td></tr>
<tr><td><a href="#invalid-manifest-metadata"><code>invalid-manifest-metadata</code></a></td><td><code>authors</code> は <code>名前 &lt;メールアドレス&gt;</code> の形式で書く。ただし、メーリングリストは <code>&lt;メールアドレス&gt;</code> だけでもよい。<code>homepage</code> には、<code>repository</code> とも <code>documentation</code> とも異なる URL を書く。<code>license</code> は SPDX の形式で書く。<code>description</code> はパッケージ名で始めず、1行目を1文だけにし、各行を80文字以内にする。</td><td><a href="https://doc.rust-lang.org/nightly/style-guide/cargo.html#metadata-conventions">Rust Style Guide</a>、<a href="https://doc.rust-lang.org/cargo/reference/manifest.html#the-homepage-field">Cargo Book</a></td></tr>
<tr><td><a href="#rust-in-package-name"><code>rust-in-package-name</code></a></td><td>パッケージ名に <code>rs</code> や <code>rust</code> を付けない。</td><td><a href="https://rust-lang.github.io/api-guidelines/naming.html#c-case">Rust API Guidelines</a></td></tr>
<tr><td><a href="#old-edition"><code>old-edition</code></a></td><td><code>edition</code> は 2024 にする。</td><td>独自</td></tr>
<tr><td><a href="#missing-workspace-lints"><code>missing-workspace-lints</code></a></td><td>ワークスペースに lint の設定がある場合は、すべてのパッケージでその設定を継承する。</td><td>独自</td></tr>
<tr><td><a href="#unshared-dependency"><code>unshared-dependency</code></a></td><td>同じ依存クレートの <code>version</code> がパッケージごとに異なる場合は、<code>[workspace.dependencies]</code> にまとめる。<code>[workspace.dependencies]</code> にある依存クレートは、各パッケージで必ず継承する。</td><td>独自</td></tr>
<tr><td><a href="#unlisted-package"><code>unlisted-package</code></a></td><td>パッケージは、ワークスペースの <code>members</code> か <code>exclude</code> に書く。ただし、<code>path</code> の依存として自動でワークスペースに入るパッケージは、書かなくてもよい。</td><td>独自</td></tr>
</table>

コード例の `// file:` と `# file:` は、その行に続くコードを書くファイルのパスを表す。

## 全般

### syntax-error

ファイルは UTF-8 で保存し、構文エラーを残さない。

悪い例:

```rust
fn main( {}
```

良い例:

```rust
fn main() {}
```

### comment

コメントは書かず、名前とコードで意図を伝える。例外として書けるのは、`unsafe` を使う文の直前に置く `// SAFETY:`、`unsafe` な関数などに付ける `# Safety` で始まるドキュメントコメント、clap がヘルプとして表示するドキュメントコメントだけである。`doc = include_str!("...")` 属性でファイルを取り込んでもよい。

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
    // SAFETY: `bytes` の長さは4なので、添字0は範囲内にある。
    unsafe { *bytes.get_unchecked(0) }
}
```

### comment-lint

`missing_docs`、`clippy::pedantic`、`rustdoc::all` のような、コメントを要求する lint は、ソースコードと `Cargo.toml` のどちらでも有効にしない。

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

`#[allow]` などの属性で検査を無効化しない。`quote!` で生成するコードでも、検査の無効化は禁止する。`#[automatically_derived]` は、`quote!` や `macro_rules!` の中でのみ使える。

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

`Cargo.toml` や `.cargo/config.toml` の設定で検査を緩めない。`deny.exceptions.toml` は作成しない。

次の設定とファイルを禁止する。

- `Cargo.toml` の `[lints]` と `[workspace.lints]` にある `allow`
- `Cargo.toml` の `[package.metadata.cargo-machete]` と `[workspace.metadata.cargo-machete]` にある `ignored`。パッケージ名とライブラリ名が異なるために、使用中の依存クレートが未使用と誤検出される場合は、代わりに `renamed = { rustls-webpki = "webpki" }` のように書く。
- `.cargo/config.toml` の `[alias]` にある `clippy`、`deny`、`fmt`、`machete`
- `.cargo/config.toml` の `[env]` にある、`CLIPPY_` で始まる環境変数
- `.cargo/config.toml` の `[build]` と `[target.名前]` の `rustflags` にある `-A`、`--allow`、`--cap-lints`、`--force-warn`、`@ファイル`
- `.cargo/config.toml` の `include`。読み込まれるファイルの設定を検査できないため、禁止する。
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

Rust のコードは `.rs` ファイルに書く。`include!` で読み込むファイルと、`Cargo.toml` でターゲットに指定するファイルも `.rs` ファイルにする。ただし、ビルド時に生成されるファイル（`OUT_DIR` にあるファイルか、`env!(...)` でパスを指定するファイル）を `include!` で読み込む場合は対象外とする。

悪い例:

```rust
include!("tables.in");
```

良い例:

```rust
mod tables;
```

### disabled-code

`#[cfg(false)]` や `#[cfg(any())]` のように、どの環境でも偽になる条件を付けてコードを残さない。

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

`#[ignore]` でテストを無効化しない。`cfg_attr` で条件を付けた `#[ignore]` も禁止する。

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

テストを含むターゲットを、`Cargo.toml` の `test = false`、`autolib = false`、`autobins = false`、`autotests = false` でテストの対象から外さない。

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

`main` の前後に自動で実行されるコードを書かない。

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

Rust の unstable な機能を使わない。stable の rustc がエラーにしない `#![cfg_attr(nightly, feature(...))]` も禁止する。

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

見えない文字をソースコードに直接書かない。文字列リテラルに必要な場合は、`\u{200D}` のようにエスケープする。タブは `\t` と書く。ただし、全角空白、直前の文字の字形を指定する異体字セレクタ（絵文字に付く U+FE0F など）、絵文字同士をつなぐ U+200D は、直接書いてもよい。

悪い例:

```rust
const JOINED: &str = "a‍b";
```

良い例:

```rust
const JOINED: &str = "a\u{200D}b";
```

### long-line

1行は100文字以内にする。複数行にわたる生文字列リテラルの中身は、文字数に含めない。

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

行末に空白を残さない。文字列リテラルの中にある行末も対象とする。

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

`use` で `*` を使わず、インポートする名前を列挙する。ただし、`mod tests { ... }` のようなインラインモジュールでは、`use super::*` を使ってもよい。

悪い例:

```rust
use std::collections::*;
```

良い例:

```rust
use std::collections::HashMap;
```

### glob-re-export

`*` による再エクスポートは、自分の子モジュールに対してのみ使う。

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

`use` の `{}` の中には名前だけを書き、`collections::HashMap` のようなパスを書かない。また、`use` を `{}` で始めない。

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

関数を直接インポートせず、モジュールをインポートして `モジュール::関数()` の形で呼び出す。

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

型や関数をフルパスで書かない。型は `use` でインポートし、型名だけで書く。ただし、`Error` と `Result` は `io::Error` のようにモジュール名を付けてもよい。関数は、呼び出す場合も値として渡す場合も `モジュール::関数` の形で書く。`use` でインポートしたモジュールか、同じファイルで宣言した `mod` から始まるパスであれば、`モジュール::子モジュール::関数` のように長くなってもよい。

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

標準ライブラリと anyhow のトレイトのうち、メソッドを呼び出すためにインポートするトレイト（`Read`、`CommandExt`、`Context` など）は、使う関数が1つだけであれば、その関数の中で `use` する。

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

ほかのクレートの非公開 API（名前が `__export`、`__internal`、`__macro`、`__private`、`__rt`、`_private` のいずれかで始まる API）を使わない。

悪い例:

```rust
use serde::__private::from_utf8_lossy;
```

良い例:

```rust
use serde::Serialize;
```

### imported-variant

enum のバリアントは `use` でインポートせず、`型::バリアント` と書く。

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

アイテムは、`extern crate`、`use`、`mod`、その他の順に並べる。`extern crate` 同士と `mod` 同士は、rustfmt と同じ名前順に並べる。ただし、`#[macro_use]` を付けた `extern crate` と `mod`、マクロの呼び出し、同じファイルで定義したマクロの `use` は、どの位置に書いてもよい。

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

子モジュールを持つモジュールには、`mod 名前;` と `pub use` だけを書く。`mod 名前 { ... }` は、`#[cxx::bridge]` のようなマクロを付ける場合にのみ使える。クレートルートには、`extern crate`、マクロの呼び出し、`main` 関数、手続きマクロの関数も書ける。クレートルートに `main` 関数か手続きマクロの関数がある場合は、`pub` のない `use` も書ける。テストコードは対象外とする。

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

公開するアイテムが1つだけで、それが型かトレイトであるファイルには、そのアイテムと同じ名前を付ける。たとえば、`HttpClient` を公開するファイルは `http_client.rs` か `http/client.rs` にする。`http_client/client_trait.rs` のように、ファイルの代わりにフォルダへ同じ名前を付けてもよい。テストコード、`examples`、ビルドスクリプトは対象外とする。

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

`*` でまとめてインポートさせるための `prelude` モジュールを作らない。

悪い例:

```rust
pub mod prelude;
```

良い例:

```rust
pub mod shapes;
```

### path-attribute

`#[path]` でモジュールのファイルパスを変更しない。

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

`#![...]` はファイルの先頭にのみ書く。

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

コンストラクタには、`with_〜` ではなく `new_with_〜` という名前を付ける。`Result` を返す `new` と `new_〜` は、先頭に `try_` を付けて `try_new` と `try_new_〜` にする。`open` のような動詞の名前は使ってもよい。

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

フィールドを読み書きするメソッドには、操作に応じて `name`、`name_mut`、`set_name`、`take_name`、`replace_name`、`with_name` のような名前を付ける。`&mut` を返す `as_〜` は `as_mut_〜` にする。`&self` から値を返すメソッドと、`&mut self` から `&mut` を返すメソッドは、`self` 以外に引数がなければ、名前を `get_` で始めない。ただし、`async` メソッドと `Result` を返すメソッドの名前は、`get_` で始めてもよい。`get_mut` のように標準ライブラリにある名前は対象外とする。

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

ほかのクレートの型にメソッドを追加するトレイトには、`Ext` で終わる名前を付ける。`pub` や `pub(crate)` を付けたトレイトは対象外とする。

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

型、トレイト、型エイリアスの定義では、ライフタイムに1文字の名前を使わず、意味のわかる名前を付ける。関数と `for<...>` では、1文字のライフタイムを2つまで使ってもよい。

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

名前に英字1文字の単語を含めない。ただし、最後の単語と冠詞の `a` は1文字でもよい。末尾の `_mut` は単語として数えない。

悪い例:

```rust
pub const X_MIN: u32 = 1;
```

良い例:

```rust
pub const MIN_X: u32 = 1;
```

### misnamed-iterator-type

公開するイテレータの型名は、そのイテレータを返す公開メソッドの名前で終わらせる。たとえば、`iter()` が返す型の名前は `Iter` や `NodeIter` にする。`WalkBuilder` の `build()` のように、ビルダーのメソッドが返す型は対象外とする。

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

予約語を名前に使う場合は、`krate`、`konst`、`strukt`、`typ` のように綴りを変えず、`crate_` のように末尾に `_` を付ける。`r#type` のような raw identifier を使ってもよい。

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

引数の型には、`&OsString` や `Option<&String>` のようなコンテナへの参照ではなく、`&OsStr` や `Option<&str>` のような中身への参照を使う。`&String`、`&Vec<T>`、`&PathBuf` は Clippy が検査する。

悪い例:

```rust
pub fn greet(name: Option<&String>) {}
```

良い例:

```rust
pub fn greet(name: Option<&str>) {}
```

### into-parameter

アプリケーションの関数の引数には、`impl Into<T>` や `Option<impl Into<T>>` ではなく、変換後の型である `T` や `Option<T>` を使う。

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

`String` や `Vec` のようにクローンのコストが高いフィールドの getter は、クローンではなく参照を返す。クローンを返すメソッドには、`to_` で始まる名前を付ける。`#[wasm_bindgen]` のようなマクロを付けた `impl` は対象外とする。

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

`R: Read` や `impl Write` のようなジェネリックな引数は、`&mut` を付けずに値で受け取る。ただし、`R: Read + Clone` のように、`&mut R` が実装しないトレイトも必要な場合は対象外とする。再帰する関数では値で受け取れないため、`&mut dyn Write` を使う。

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

関数の最初の文で引数をクローンする場合は、その引数を参照ではなく値で受け取る。引数のクローンを代入するだけの `set_〜` でも、引数を値で受け取る。ただし、クローンした後に元の引数も使う関数は対象外とする。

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

`new`、`new_〜`、`try_new`、`try_new_〜` という名前で、同じファイルで定義した型を返す関数は、その型の `impl` の中に書く。テストコードは対象外とする。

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

2つ以上の値をまとめる場合は、タプルではなく名前付きフィールドを使う。構造体、enum のバリアント、型エイリアスを対象とする。`PhantomData` は値として数えない。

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

derive で生成できる `impl` を手で書かない。構造体の各フィールドを順に処理するだけの `Clone`、`Debug`、`Hash`、`Ord`、`PartialEq` の `impl` と、中身が空の `Copy`、`Eq` の `impl` を対象とする。ただし、`Eq` は、すべてのフィールドが浮動小数点数以外のプリミティブ型である場合に限る。型引数を持つ型は対象外とする。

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

型の値を作る関数 `new`（引数なし）、`from`、`from_str`、`try_from` を定義する場合は、対応する標準トレイト（それぞれ `Default`、`From`、`FromStr`、`TryFrom`）も実装する。Clippy が検査しない非公開の型も対象とする。ただし、引数の参照に `'text` のようなライフタイムを付けた `from_str` は対象外とする。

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

イテレータ、Future、Stream の型には `#[must_use]` を付ける。これらの型は使われるまで何も処理しないため、`#[must_use]` がないと使い忘れに気づけない。`Drop` を実装する型は対象外とする。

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

スマートポインタ（`Deref` の `Target` が型引数である型）には、`self` を受け取るメソッドを定義しない。スマートポインタのメソッドが、参照先の型にある同名のメソッドを隠してしまうためである。非公開のメソッドも対象とする。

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

`Clone`、`Debug`、`Display` などのトレイト境界は、型の定義ではなく、その境界が必要な `impl` に書く。`Drop` を実装する型は対象外とする。また、ほかの型（`Vec` や `Option` などの標準ライブラリの型を除く）に渡す型引数も対象外とする。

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

`TryInto` ではなく `TryFrom` を実装する。`Into` の実装は、Clippy の `from_over_into` が検査する。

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

`drop` の中で `assert!` や `debug_assert!` などのマクロを使わない。パニックの処理中に `drop` が再びパニックすると、プログラムが強制終了するためである。`const` ブロックの中とテストコードは対象外とする。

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

`Debug` の実装では、必ず何かを出力する。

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

1つの型に付ける `#[derive(...)]` は、1つにまとめる。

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

フィールドのない構造体は、`{}` を付けずに `struct Marker;` と書く。ただし、`Serialize` か `Deserialize` を実装する構造体は、`{}` を外すと JSON などでの表現が変わるため、対象外とする。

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

この節の「エラー型」は、名前が `Error` で終わる型と、`Error` トレイトを実装する型を指す。テストコードで定義した型は含まない。

### missing-error-copy

すべてのフィールドが `Copy` であるエラー型には、`Copy` を実装する。フィールドの型は、プリミティブ型、標準ライブラリの `Duration` などの型、同じパッケージの型について、`Copy` かどうかを検査する。`Drop` を実装する型と `#[non_exhaustive]` を付けた型は対象外とする。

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

エラーは、`String` や `()` ではなく専用のエラー型で返す。関数の戻り値、型エイリアス、関連型を対象とし、非公開の関数も検査する。ただし、ビルドスクリプトと `examples` では `String` を使ってもよい。テストコードと、トレイトの `impl` にある関数の戻り値は対象外とする。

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

ライブラリで使う `Box<dyn Error>` や `Arc<dyn Error>` には、`Send + Sync` を付ける。関数の戻り値、型エイリアス、関連型、エラー型のフィールドを対象とし、非公開の関数も検査する。テストコードと、トレイトの `impl` にある関数の戻り値は対象外とする。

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

`#[error("...")]` のメッセージは小文字で始め、末尾に句読点、`!`、`?`、`:` を付けない。`Rust` や `Cargo.toml` のような名前で始める場合は、名前をバッククォートで囲む。ただし、`HTTP` や `GitHub` のように大文字を2つ以上含む語は、バッククォートで囲まなくてもよい。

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

エラー型には `Debug` を実装し、`thiserror::Error` を derive する。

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

エラーメッセージに、元のエラー（`#[from]` か `#[source]` を付けたフィールド、または `source` という名前のフィールド）を含めない。エラーを表示する側が元のエラーも続けて表示するため、含めると内容が重複する。元のエラーのメッセージだけを表示する場合は、`#[error(transparent)]` を使う。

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

ライブラリでは anyhow を使わず、呼び出し側がエラーの原因を区別できる型を返す。テストコードは対象外とする。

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

タプルの要素は、`.1` のように番号で参照せず、`let (a, b) = ...` で分解して名前を付ける。ただし、`.0` はフィールドが1つのタプル構造体と区別できないため、検査しない。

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

`parse`、`collect`、`into`、`sum`、`serde_json::from_str` のように、戻り値の型を呼び出し側が決める関数の結果を変数に代入する場合は、変数に型注釈を書く。ただし、結果を `if let`、`match`、`let ... else` で受ける場合と、`map_err` などにクロージャを渡す場合は、`parse::<u8>()` のように関数側で型を指定してもよい。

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

空でないことを確認してから `[0]` で参照したり、`contains_key` で確認してから `[key]` で参照したりせず、`let Some(...)` で要素を取り出す。`if` や `while` の中での参照に加えて、空の場合に `return`、`break`、`continue` で抜けた後の参照も対象とする。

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

`for` の行に書けるイテレータアダプタは、`.enumerate()` のようにクロージャを取らないアダプタ1つまでとする。それ以外の場合は、組み立てたイテレータを先に変数へ代入する。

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

文字列リテラルに値を埋め込む場合は、`replace` ではなく `format!` を使う。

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

参照と値を比較する場合は、値に `&` を付けず、参照に `*` を付ける。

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

範囲の端に計算式を書く場合は、その式を括弧で囲む。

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

アトミック変数のメモリオーダリングには `SeqCst` を使う。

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

マクロの名前は snake_case、derive マクロの名前は PascalCase にする。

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

`macro_rules!` の定義は `{}` で囲む。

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

型を定義する公開マクロは、その型に付ける属性と可視性も引数で受け取る。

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

`Cargo.toml` は、Rust Style Guide の書式に従って書く。

次の書式を検査する。

- 空行は、`[...]` の前にだけ1行入れる。
- キーはインデントせず、不要な引用符で囲まない。
- `=` の前後に空白を1つずつ入れる。
- 行末に空白を残さない。
- 1行は100文字以内にする。ただし、値が URL だけの行と `[...]` の行は対象外とする。
- 配列と、`[dependencies.名前]` のような依存クレートのテーブルは、1行に収まる場合は1行で書く。ただし、コメントを含む配列とテーブルは対象外とする。
- 1行に収まらない配列は、4文字インデントして1行に1要素ずつ書き、各要素の後に `,` を付ける。
- `{ ... }` 形式のテーブルは、途中で改行しない。
- 改行を含む文字列は、`\n` を使わず、`"""` で囲んで書く。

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

`[package]` をファイルの先頭に置き、キーを名前順に並べる。ただし、`[package]` では `name` と `version` を最初に、`description` を最後に書く。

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

`authors` は `名前 <メールアドレス>` の形式で書く。ただし、メーリングリストは `<メールアドレス>` だけでもよい。`homepage` には、`repository` とも `documentation` とも異なる URL を書く。`license` は SPDX の形式で書く。`description` はパッケージ名で始めず、1行目を1文だけにし、各行を80文字以内にする。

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

ワークスペースに lint の設定がある場合は、すべてのパッケージでその設定を継承する。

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

同じ依存クレートの `version` がパッケージごとに異なる場合は、`[workspace.dependencies]` にまとめる。`[workspace.dependencies]` にある依存クレートは、各パッケージで必ず継承する。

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

パッケージは、ワークスペースの `members` か `exclude` に書く。ただし、`path` の依存として自動でワークスペースに入るパッケージは、書かなくてもよい。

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
