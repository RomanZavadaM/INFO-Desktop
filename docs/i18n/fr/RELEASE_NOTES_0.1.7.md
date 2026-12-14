# INFO Desktop v0.1.7

Nouveautés 0.1.7 : avertissement et renouvellement de la clé depuis la console (`key status`, `key renew`), `diagnostics` et `published` en lecture seule.

La clé est valable 30 jours après l'enregistrement ou le dernier renouvellement. `key status` affiche la date et les jours restants ; `key renew` renouvelle une clé encore valide. À partir de 3 jours avant la fin, chaque commande qui contacte le serveur ajoute un avertissement.

Une clé expirée ou révoquée ne peut pas être renouvelée (HTTP 401) : créez un nouveau fichier d'enregistrement sur le serveur et importez-le dans la fenêtre.

Vérifié sous Windows avec un serveur réel : commandes de lecture, `create`, `save`, `defer`, `skip`, `publish`, `diagnostics`, `published`, `key status`, `key renew`. Non vérifié : `settings apply --yes`, `settings rollback --yes`, `themes save`, l'avertissement à 3 jours, macOS, Linux.
