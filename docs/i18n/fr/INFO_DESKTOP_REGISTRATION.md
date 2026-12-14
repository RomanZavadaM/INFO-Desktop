# Enregistrement de l'appareil

`info-desktop-registration/1`

Installez Desktop, importez le fichier d'enregistrement, activez l'appareil, travaillez. Le fichier contient serveur, port, identifiant et jeton à usage unique, leur expiration et la CA publique.

Après l'inscription le serveur renvoie `device_id` et `device_secret` ; le secret reste dans le magasin sécurisé, le serveur garde son empreinte.

La clé est valable 30 jours. `POST /api/info-desktop-registration/v1/rotate` en fournit une nouvelle ; l'ancienne fonctionne un moment (60 minutes). Une clé expirée ou révoquée est refusée (401).
