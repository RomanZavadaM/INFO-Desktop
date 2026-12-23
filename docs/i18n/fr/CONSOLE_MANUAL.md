# Mode console d'INFO Desktop : manuel

État : version stable 0.1.10. Deux modes : par la fenêtre ouverte et autonome.

## Présentation

`info-desktop-cli` affiche la file, explique les routes, crée, modifie et publie, gère les réglages XLSX et les thèmes. La clé vient du même magasin sécurisé et n'est jamais affichée.

## Modes

- **Par la fenêtre ouverte :** cochez « Autoriser la console à travailler par cette fenêtre ». Accès local (127.0.0.1) avec mot de passe à usage unique ; la clé n'est pas transmise.
- **Autonome :** utilise le profil de connexion écrit par la fenêtre (sans clés) et la clé du système.
- `--mode auto` (défaut), `--mode app`, `--mode alone` ; `--profile` sans `--mode` signifie autonome.

## Premier lancement

1. Connectez-vous dans la fenêtre (avec notre serveur le VPN doit être actif).
2. La fenêtre écrit le profil ; à la main : `profile set --server ADDRESS --port PORT --device-id ID --ca-file FILE`.
3. Vérifiez : `info-desktop-cli status`.

## Commandes

Lancez `info-desktop-cli` sans arguments pour l'aide complète.

| Tâche | Commande |
|---|---|
| Liste des canaux | `channels` |
| Rapport de diagnostic du serveur (lecture seule) | `diagnostics` |
| État des autres plateformes (lecture seule ; si le serveur le fournit) | `outputs` |
| Texte d’un élément pour une autre plateforme | `outputs render <id>` |
| Publication supplémentaire sur une autre plateforme | `outputs post --platform whatsapp --channel <code> --text-file post.txt [--item <id>]` |
| Lignes publiées d'un canal (lecture seule) | `published --channel CODE [--hours N]` |
| Validité de la clé | `key status`, `key renew` |
| File | `queue list [--limit N] [--cursor N] [--channel CODE] [--bucket GROUP]` |
| Élément et sources | `queue show ID` |
| Pourquoi dans ce canal | `why ID --channel CODE [--scope route\|auto\|digest\|instant\|relevance]` |
| Créer un élément | `create --channel CODE --title TEXT (--text TEXT \| --text-file FILE) [--url URL]` |
| Modifier un élément | `save ID --title TEXT (--text TEXT \| --text-file FILE) [--channel CODE]` |
| Ignorer, reporter, publier | `skip ID`, `defer ID [--minutes N]`, `publish ID` |
| Réglages XLSX | `settings status`, `settings download --out FILE`, `settings check FILE`, `settings probe [--hours N]`, `settings probe-status`, `settings apply [--without-probe] [--yes]`, `settings rollback [--yes]` |
| Thèmes et mots | `themes list`, `themes test ...`, `themes save ...` |

## Durée de validité de la clé

La clé est valable 30 jours après l'enregistrement ou le dernier renouvellement. `key status` affiche la date et les jours restants ; `key renew` renouvelle une clé encore valide. À partir de 3 jours avant la fin, chaque commande qui contacte le serveur ajoute un avertissement.

```
info-desktop-cli key status
info-desktop-cli key renew
```

Une clé expirée ou révoquée ne peut pas être renouvelée (HTTP 401) : créez un nouveau fichier d'enregistrement sur le serveur et importez-le dans la fenêtre.

## Modifier les réglages

`settings check`, puis `settings probe` et `settings probe-status`, puis `settings apply`. Sans `--yes`, la commande montre seulement ; le fichier vérifié est appliqué tel quel. Annulation : `settings rollback --yes`. La publication ne demande pas de confirmation.

## Codes de sortie

0 succès, 1 erreur de commande, 2 arguments incorrects, 3 pas de connexion ou de clé, 4 refus du serveur.

## Ce qui a été vérifié

Vérifié sous Windows avec un serveur réel : commandes de lecture, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Non vérifié : `settings apply --yes`, `settings rollback --yes`, `themes save`, l'avertissement à 3 jours, macOS, Linux.
