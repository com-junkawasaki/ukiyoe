# GitHub Pages デプロイメントガイド

このプロジェクトでは、GitHub Pages を使用して UI フレームワークのデモサイトを公開しています。以下のガイドでは、サイトのデプロイ方法と更新方法について説明します。

## デモサイトの URL

デモサイトは次の URL でアクセスできます：
[https://yourusername.github.io/render.hokusai.co.jp](https://yourusername.github.io/render.hokusai.co.jp)

※ `yourusername` を実際の GitHub ユーザー名に置き換えてください。

## 自動デプロイメント

このリポジトリには GitHub Actions ワークフローが設定されており、`main` ブランチに変更がプッシュされると自動的にデモサイトが更新されます。ワークフロー設定は `.github/workflows/gh-pages.yml` にあります。

## 手動でのデプロイ設定

自動デプロイが設定されていない場合、以下の手順で GitHub Pages を設定できます：

1. GitHub リポジトリのページに移動
2. 「Settings」タブをクリック
3. 左サイドバーの「Pages」をクリック
4. 「Source」セクションで：
   - 「Deploy from a branch」を選択
   - ブランチ選択で「main」を選択
   - フォルダ選択で「/docs」を選択
5. 「Save」ボタンをクリック

設定後、GitHub がサイトをビルドしデプロイするまで数分かかる場合があります。デプロイが完了すると、ページの上部に公開 URL が表示されます。

## デモサイトの更新

デモサイトのソースコードは `docs/` ディレクトリにあります。サイトを更新するには：

1. `docs/` ディレクトリ内のファイルを編集
2. 変更をコミットして `main` ブランチにプッシュ
3. GitHub Actions が自動的にサイトを再デプロイ

## デモサイトの構造

```
docs/
├── index.html        # メインの HTML ファイル
├── styles.css        # スタイルシート
├── script.js         # メインの JavaScript ファイル
├── wasm/             # WASM モジュール（実際のデプロイ用）
│   └── hokusai_ui.js    # WASM モジュールプレースホルダー
├── .nojekyll         # Jekyll 処理を無効化するファイル
└── README.md         # デモサイトの説明
```

## WASM モジュールの追加

実際の実装では、Rust コードをコンパイルして生成された WebAssembly モジュールを `docs/wasm/` ディレクトリに配置します：

1. WASM モジュールをビルド：
   ```
   wasm-pack build --target web
   ```

2. 生成されたファイルを `docs/wasm/` ディレクトリにコピー

3. 必要に応じて `index.html` と `script.js` を更新して実際の WASM モジュールを使用するように変更

## カスタマイズ

デモサイトをカスタマイズするには：

- `index.html`: ページの構造を変更
- `styles.css`: 見た目とレイアウトを変更
- `script.js`: コンポーネントのデモロジックを変更

新しいコンポーネントのデモを追加する場合は、`script.js` に新しい関数を作成し、ボタンを `index.html` に追加してください。 