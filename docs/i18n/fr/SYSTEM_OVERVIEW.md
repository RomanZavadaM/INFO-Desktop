# INFO Desktop — Vue d'ensemble

INFO Desktop est un poste de rédaction distinct pour les serveurs compatibles INFO. Le client gère l'interface, la langue, les aperçus et les actions autorisées ; le serveur les données, droits, routage, publication et audit. Desktop **n'est pas un second serveur**.

Transport : `info-desktop-protocol/1`, TLS avec CA privée, GET authentifiés et POST autorisés, clé dans le magasin sécurisé. La passerelle INFO n'est accessible que par VPN.

La console et la fenêtre partagent le paquet `src-tauri/core`. La date d'expiration (sans la clé) est dans `key.json` ; le renouvellement passe par le transport commun.
