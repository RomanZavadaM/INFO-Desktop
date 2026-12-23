# INFO Desktop — Manuel utilisateur

Version stable actuelle : **0.1.10**. [Télécharger](https://github.com/RomanZavadaM/INFO-Desktop/releases/tag/v0.1.10)

## Deux choses différentes

- **Les actions manuelles** (enregistrer, ignorer, reporter, créer, publier) vont directement au serveur et ne sont pas écrites dans le XLSX.
- **Les réglages XLSX et les thèmes** modifient les règles automatiques des canaux en service.

## Connexion

1. Installez INFO Desktop et choisissez la langue.
2. Importez le fichier d'enregistrement fourni par l'administrateur.
3. L'appareil est activé une fois ; la clé reste dans le magasin sécurisé du système.
4. Cliquez sur **Se connecter**.

## Durée de validité de la clé

La clé est valable 30 jours. La fenêtre la renouvelle à la connexion lorsqu'il reste 7 jours ou moins : ouvrez l'application au moins toutes les trois semaines. Si « HTTP 401 » s'affiche, elle a expiré : importez un nouveau fichier d'enregistrement. La console avertit 3 jours avant.

## Travail avec la file

- à gauche les canaux, au centre la file éditoriale, à droite l'élément avec sources, traductions et médias ;
- modifiez titre, texte et canal puis **Enregistrer**, ou enregistrez et passez au suivant ;
- **Ignorer**, **+1 heure**, **Créer** et **Publier** seulement avec l'autorisation du serveur.

L'éditeur montre le texte mis en forme ; B, I, U, citation et lien agissent sur la sélection, « Code HTML » ouvre la source. Le collage se fait en texte brut.

## Première configuration

Le bouton « Première configuration » fonctionne sans serveur et crée `info-first-setup.xlsx` sur votre ordinateur ; rien n'est envoyé. Placez le fichier sur le serveur, chargez-le avec le point 1 de `info menu`, puis supprimez-le : il contient des accès.

## Publication sur une autre plateforme

Sous l’éditeur se trouvent des onglets de plateformes. L’onglet d’une plateforme (par exemple WhatsApp) a son propre texte : repris de l’éditeur puis modifié séparément. Choisissez un canal et appuyez sur « Publier » : c’est une publication **supplémentaire**, l’état dans Telegram ne change pas. Faites-le avant la publication Telegram, car un élément publié quitte la file.

## Réglages du serveur (XLSX)

Dans « Réglages » : téléchargez le fichier actuel, modifiez une copie, vérifiez-la, lancez l'essai « ce qui change », appliquez après confirmation ; « Annuler » revient à l'état précédent. Droits `settings.read` et `settings.write` requis.

« Thèmes » : choisissez un thème, modifiez les mots (`mot*` — début de mot, `mot!` — exactement cette forme), testez sur un titre et enregistrez.

Réglages et thèmes modifient des canaux **en service**. L'annulation ne supprime pas les publications ; faites toujours l'essai avant.

## Autres plateformes

Si le serveur publie aussi sur d’autres plateformes, un bouton **« Autres plateformes »** apparaît en haut. Pour chaque canal : dernière publication, nombre sur 24 heures, file d’attente, arrêt ou erreur de la dernière exécution. Consultation seule : rien n’est publié d’ici. Console : `outputs`.

## Mode console

`info-desktop-cli` fait ce que fait la fenêtre, par la fenêtre ouverte ou en autonome. Manuel : [CONSOLE_MANUAL](CONSOLE_MANUAL.md).

## Sécurité

Ne transmettez jamais le fichier d'enregistrement ni la clé. La clé n'existe que dans le magasin sécurisé du système.

## À propos
Le petit bouton ⓘ à côté du choix de la langue : version, courte description, aide et licence.
