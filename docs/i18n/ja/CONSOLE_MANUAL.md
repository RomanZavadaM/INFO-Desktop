# INFO Desktop コンソールモード：マニュアル

状態：安定版 0.1.10。開いたウィンドウ経由と単独の二つのモードがあります。

## 概要

`info-desktop-cli` はキューの表示、ルートの説明、項目の作成・編集・公開、XLSX 設定とテーマの操作を行います。キーは同じ安全な保管庫から取得し、表示されません。

## モード

- **開いたウィンドウ経由：**「このウィンドウ経由でコンソールを許可」にチェック。ローカル（127.0.0.1）と一回限りのパスワードで、キーは渡しません。
- **単独：**ウィンドウが書き込んだ接続プロファイル（キーなし）と OS のキーを使います。
- `--mode auto`（既定）、`--mode app`、`--mode alone`。`--mode` なしの `--profile` は単独です。

## 初回実行

1. アプリのウィンドウで接続します（当サーバーでは VPN が必要です）。
2. プロファイルはウィンドウが書き込みます。手動の場合：`profile set --server ADDRESS --port PORT --device-id ID --ca-file FILE`。
3. 確認：`info-desktop-cli status`。

## コマンド

引数なしで `info-desktop-cli` を実行すると全ヘルプが表示されます。

| 作業 | コマンド |
|---|---|
| チャンネル一覧 | `channels` |
| サーバー診断レポート（読み取り専用） | `diagnostics` |
| 他のプラットフォームの状態（読み取り専用、サーバーが提供する場合） | `outputs` |
| 他のプラットフォーム向けの素材テキスト | `outputs render <id>` |
| 他のプラットフォームへの追加公開 | `outputs post --platform whatsapp --channel <code> --text-file post.txt [--item <id>]` |
| チャンネルの公開済み行（読み取り専用） | `published --channel CODE [--hours N]` |
| キーの有効期限 | `key status`, `key renew` |
| キュー | `queue list [--limit N] [--cursor N] [--channel CODE] [--bucket GROUP]` |
| 項目と情報源 | `queue show ID` |
| このチャンネルにある理由 | `why ID --channel CODE [--scope route\|auto\|digest\|instant\|relevance]` |
| 項目の作成 | `create --channel CODE --title TEXT (--text TEXT \| --text-file FILE) [--url URL]` |
| 項目の編集 | `save ID --title TEXT (--text TEXT \| --text-file FILE) [--channel CODE]` |
| スキップ、延期、公開 | `skip ID`, `defer ID [--minutes N]`, `publish ID` |
| XLSX 設定 | `settings status`, `settings download --out FILE`, `settings check FILE`, `settings probe [--hours N]`, `settings probe-status`, `settings apply [--without-probe] [--yes]`, `settings rollback [--yes]` |
| テーマと語 | `themes list`, `themes test ...`, `themes save ...` |

## デバイスキーの有効期限

キーは登録または前回の更新から30日有効です。`key status` は期限と残り日数を表示し、`key renew` は有効なキーを更新します。終了の3日前から、サーバーに接続する各コマンドが警告を追加します。

```
info-desktop-cli key status
info-desktop-cli key renew
```

期限切れや失効したキーは更新できません（HTTP 401）。サーバーで新しい登録ファイルを作成し、ウィンドウで読み込んでください。

## 設定の変更

`settings check`、次に `settings probe` と `settings probe-status`、その後 `settings apply`。`--yes` がなければ表示のみで、確認したファイルがそのまま適用されます。戻すには `settings rollback --yes`。公開に確認は不要です。

## 終了コード

0 成功、1 コマンドエラー、2 引数の誤り、3 接続またはキーなし、4 サーバーの拒否。

## 確認済みの内容

Windows で実サーバーを使って確認：読み取りコマンド、`create`、`save`、`defer`、`skip`、`publish`、`diagnostics`、`published`、`key status`、`key renew`。未確認：`settings apply --yes`、`settings rollback --yes`、`themes save`、3日前の警告そのもの、macOS、Linux。
