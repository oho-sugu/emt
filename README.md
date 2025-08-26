# emt

`emt`は、ローカルで動作する大規模言語モデル (LLM) を利用したコマンドラインツールです。`awk`や`sed`のようなテキスト処理ツールのように、標準入力から受け取ったテキストを1行ずつLLMで処理し、その結果を標準出力へ出力します。

-----

## 使い方

`emt`は、例えば以下の形式で実行します。

```bash
cat input.txt | emt "[プロンプト]"
```

`[プロンプト]`には、標準入力から受け取るテキストに対する命令を記述します。`emt`は入力の各行をプロンプトの一部としてLLMに渡し、生成された応答を1行ずつ標準出力へ出力します。

コンテキストは各行で共有しないので、その行だけで完結する処理しか正しく処理できません。

-----

## 利用例

### 日本語を英語に翻訳する

入力テキストを英語に翻訳したい場合、以下のようにプロンプトを記述します。

```bash
$ echo "こんにちは、世界" | emt "次の日本語を英語に翻訳してください"
Hello, world
```

### 冗長な文章を要約する

長文を簡潔にしたい場合、要約のプロンプトを使います。

```bash
$ echo "空は青く澄んでおり、太陽の光が地面を明るく照らしていた。鳥たちは楽しげにさえずり、木々の葉は風に揺れていた。" | emt "次の文章を10文字以内で要約してください"
青空、鳥鳴き
```

### JSON形式のデータを整形する

JSONデータを行ごとに処理することも可能です。

```bash
$ echo '{"name": "Alice", "age": 30}' | emt "次のJSONデータからnameの値だけを抽出してください"
Alice
```

### 日本語の人名を抜き出す

文字列中から人名を抜き出します。

```bash
$ cat testdata/testdata.txt | emt "人名を抜き出せ"
人名が含まれていません。
太郎、花子
```

また、プロンプトを工夫して処理しやすい形にできます。
```bash
$ cat testdata/testdata.txt | emt "人名を抜き出せ、含まれていない場合はNoneを出力せよ"
None
太郎、花子
```

### ユーザーレビューのポジネガ判定

ユーザーレビューの羅列のファイルを与えて、PositiveかNegativeかを判定させます。

```bash
$ cat testdata/testreview.txt | emt "レビューをPositiveとNegativeに分類してください。出力はPositiveとNegativeとする。"
Positive
Negative
Negative
```

-----

## その他のオプション

`--help`か`-h`でヘルプが表示されます。

```bash
$ emt --help
Usage: emt.exe [OPTIONS] <PROMPT>

Arguments:
  <PROMPT>  User Prompt

Options:
  -s, --server <SERVER>  API End point [default: localhost:1234]
  -m, --model <MODEL>    AI Model [default: qwen/qwen3-4b-2507]
  -v, --validate         Validation option. If true validate response is in input line
      --csv              CSV output option. Output Input string and Output string with CSV form
  -h, --help             Print help
  -V, --version          Print version
```

`-s` `--server`     ローカルで動作するLM StudioのEndPointを指定します。`-s "localhost:1234"`など。
`-m` `--model`      LLMモデルを指定します。動作確認しているのは現時点では`qwen/qwen3-4b-2507`のみです。あらかじめLM Studioの方でダウンロードしておきます。`openai-oss`系のモデルのHarmonyエンコードにはまだ対応していません。
`-v` `--validate`   バリデーションのオプションです。LLMの回答の文字列が元の入力の文字列に含まれている場合のみ出力します。ハルシネーションなどにより誤った返答になった場合にチェックする気休め程度のガードです。抜き出しタスクの際に有効だと思います。
`--csv`             入力文字列と出力文字列を「,」で区切ったCSV形式で出力します。確認等のために使えると思います。CSVフォーマット「,」でつなげただけでまじめに対応していません。

-----

## 動作環境

  * **ローカルLLM**: `emt`は、ローカルでLLMが動作している環境が必要です。`LM Studio`の`qwen/qwen3-4b-2507`で動作確認しています。LM Studioのインストールやモデルの設定などは公式などの情報を参照してください。
  * **開発環境**: Rust 1.89.0
  * **依存ライブラリ**: Cargo.toml参照

-----

## ビルド・インストール

ビルドは、`cargo build`を実行してください。リリースバイナリは`cargo build --release`を実行してください。
特別な対応は必要ありません。

インストールは適当にパスの通っているところに実行ファイルを置いてください。

-----

## 開発と貢献

とりあえず試しに作ってみたものです。無保証です。

-----

## コマンド名

常々LLMってゴーレムみたいだなって思っていたのと、
あんまりコマンド名になってない三文字でというので、
meth/emethから。
