# INFO Desktop — Manuel utilisateur

1. Install INFO Desktop.
2. Select the interface language.
3. Import the administrator-provided registration file.
4. Activate the device once; the reusable secret is stored in the OS secure credential store.
5. Connect to the INFO server.
6. Select a channel and item from the editorial queue.
7. Review sources/media, edit title/text/channel and save.
8. Use skip/defer/create/publish only when the server grants the required scopes.

Manual create sends title, text, channel and optional source URL to the server and places the result into the normal editorial queue.

Desktop n’accède pas directement à SQLite, n’utilise pas SSH comme protocole applicatif, stocke les secrets réutilisables uniquement dans le coffre sécurisé de l’OS et utilise des scopes serveur.

La validation de production du 20/10/2026 avec INFO 20261020-2040 a confirmé la création manuelle de bout en bout. Aucun SEND Telegram public n’a été effectué.

## Paramètres du serveur (XLSX)
Le bouton « Paramètres » dans l'en-tête : « Télécharger les paramètres actuels » enregistre le XLSX ; le fichier modifié se choisit avec « Choisir un fichier XLSX » - le serveur ne fait que le vérifier et affiche un résumé ; « Appliquer le fichier vérifié » l'applique après confirmation ; « Annuler la dernière application » rétablit l'état précédent. Nécessite les scopes `settings.read` et `settings.write` (délivrés à l'enregistrement). L'essai « ce qui change en 48 heures » s'exécute encore sur le serveur avec `info xlsx try-pending`.

### Essai et thèmes
« Essai : ce qui change en 48 h » lance un calcul sur le serveur (quelques minutes) et affiche un rapport par canal. Onglet « Thèmes » : choisissez un thème, modifiez les mots (`mot*` - début de mot, `mot!` - exactement cette forme), vérifiez-les sur un titre d'exemple et enregistrez ; l'annulation est dans « Paramètres ».

## Mode console

Le mode console (`info-desktop-cli`) fait comme la fenêtre : file d'attente, explication des routes, création et modification d'éléments, publication, paramètres XLSX et thèmes. Il fonctionne via la fenêtre ouverte (case « Autoriser la console à passer par cette fenêtre ») ou de manière autonome. Manuel complet : [CONSOLE_MANUAL](CONSOLE_MANUAL.md).

## Durée de validité de la clé de l'appareil

La clé est valable 30 jours. La fenêtre la renouvelle à la connexion lorsqu'il reste 7 jours ou moins. La console avertit 3 jours avant : `key status` affiche le temps restant, `key renew` renouvelle une clé encore valide. Après expiration (HTTP 401), importez un nouveau fichier d'enregistrement.
