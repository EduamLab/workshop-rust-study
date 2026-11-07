# memo

## uniq
- ファイル / 標準出力から 重複している行を取り除く
- 主に、 一意な文字列の出現回数を数える目的

## 本書で行う内容

- ファイルや標準出力に書き込む方法
- クロージャを用いて変数をキャプチャする方法
- DRY（don’t repeat yourself）の適用方法
- Write トレイト、write!、writeln! マクロの使い方
- 一時ファイルの使い方
- 変数の生存期間の指定方法

## 本書で行う実装

- `-c` オプションによる 行数カウント
- ファイルや標準入力からの読み込み、ファイルや標準出力への書き込み

## テストファイル

- empty.txt――空のファイル
- one.txt――1 行のテキストからなるファイル
- two.txt――2 行の同じテキストからなるファイル
- three.txt――4 つの一意な値からなる13 行のファイル
- skip.txt――2 つの一意な値と空行からなる4 行のファイル

```bash
# 空ファイル
% uniq tests/inputs/empty.txt
// no output

% uniq tests/inputs/one.txt
a
% uniq -c tests/inputs/one.txt
   1 a

% uniq tests/inputs/two.txt
a
% uniq -c tests/inputs/two.txt
   2 a

# 間に異なる行があると、 カウントがリセットされる
% cat tests/inputs/three.txt
a
a
b
b
a
c
c
c
a
d
d
d
d
% uniq -c tests/inputs/three.txt
   2 a
   2 b
   1 a
   3 c
   1 a
   4 d
% sort tests/inputs/three.txt | uniq -c
   4 a
   2 b
   3 c
   4 d

# 空の行は同じようにカウントされる
% cat tests/inputs/skip.txt
a

a
b
% uniq -c tests/inputs/skip.txt
   1 a
   1 
   1 a
   1 b

# 出力ファイルの指定
% uniq -c tests/inputs/two.txt out
$ cat out
2 a

# 標準入力からの読み込み
% cat tests/inputs/two.txt | uniq -c
   2 a

# 標準入力 & ファイル出力
% cat tests/inputs/two.txt | uniq -c - out
% cat out
   2 a
```

## Tips
### value_of_lossy()の戻り値: `Option<Cow<'a, str>>` -> `Option<str>`
- `map` を使えば、 Option 内の Cow に対して 処理を行い `Option<...>` を戻り値とできる
  - `value_of_lossy`: [https://docs.rs/clap_conf/latest/clap_conf/struct.ArgMatches.html#method.value_of_lossy](https://docs.rs/clap_conf/latest/clap_conf/struct.ArgMatches.html#method.value_of_lossy)
  - `Option map`: [https://doc.rust-lang.org/nightly/core/option/enum.Option.html#method.map](https://doc.rust-lang.org/nightly/core/option/enum.Option.html#method.map)
  - `Cow into_owned`: [https://doc.rust-lang.org/std/borrow/enum.Cow.html#method.into_owned](https://doc.rust-lang.org/std/borrow/enum.Cow.html#method.into_owned)

```rust
    let out_file = matches.value_of_lossy("out_file");
    ...
        Ok(Config {
        in_file: in_file.to_string(),
        out_file: out_file.map(|cow| cow.into_owned()),
        count: count,
    })

    // String::from が模範解答
    matches.value_of("out_file").map(String::from)
```

### use tempfile::NamedTempFile;
[https://docs.rs/tempfile/latest/tempfile/](https://docs.rs/tempfile/latest/tempfile/)

- Rust はテストを並列に実行する。 このため、 結果を同じダミーファイルにファイル出力するとコンフリクトする
- `tempfile::NamedTempFile` は、 一時ファイルを動的に生成し、 関数の終了時に自動的に削除する

```rust
fn run_outfile(test: &Test) -> TestResult {
let expected = fs::read_to_string(test.out)?;
let outfile = NamedTempFile::new()?;
let outpath = &outfile.path().to_str().unwrap();
Command::cargo_bin(PRG)?
.args(&[test.input, outpath])
.assert()
.success()
.stdout("");
let contents = fs::read_to_string(&outpath)?;
assert_eq!(&expected, &contents);
Ok(())
}
```

### `'static` アノテーション
[https://doc.rust-lang.org/std/keyword.static.html](https://doc.rust-lang.org/std/keyword.static.html)

- このデータがプログラムの全生存期間にわたって存在することを示す
- 型指定が必要
- 初期化時の値変更不可
- 基本的に、グローバル変数の役割

```rust
struct Test {
    input: &'static str,
    out: &'static str,
    out_count: &'static str,
}
```

### Command
[https://docs.rs/assert_cmd/latest/assert_cmd/cmd/struct.Command.html#method.assert](https://docs.rs/assert_cmd/latest/assert_cmd/cmd/struct.Command.html#method.assert)

