# INFO Desktop v0.1.7

0.1.7 の新機能：コンソールからのキー警告と更新（`key status`、`key renew`）、読み取り専用の `diagnostics` と `published`。

キーは登録または前回の更新から30日有効です。`key status` は期限と残り日数を表示し、`key renew` は有効なキーを更新します。終了の3日前から、サーバーに接続する各コマンドが警告を追加します。

期限切れや失効したキーは更新できません（HTTP 401）。サーバーで新しい登録ファイルを作成し、ウィンドウで読み込んでください。

Windows で実サーバーを使って確認：読み取りコマンド、`create`、`save`、`defer`、`skip`、`publish`、`diagnostics`、`published`、`key status`、`key renew`。未確認：`settings apply --yes`、`settings rollback --yes`、`themes save`、3日前の警告そのもの、macOS、Linux。
