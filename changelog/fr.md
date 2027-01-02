# Nouveautés (français)

Traduction de CHANGELOG.md pour la fenêtre « Nouveautés ». Même format, sections
traduites. Les versions absentes ici s'affichent en anglais.

## 0.8.1 - 2027-01-02

### Corrections
- Android : RustDo 0.8.0 se fermait dès l'ouverture sur Android 14 et versions ultérieures si vous partagez une liste et avez indiqué votre nom. Vos listes et vos tâches sont toujours là.

## 0.8.0 - 2027-01-02

### Nouveautés
- Listes de courses : transformez n'importe quelle liste depuis son menu. Les articles se rangent par rayon, ont une quantité (« Lait 2 »), vont au panier d'un toucher et reviennent depuis Racheter.
- Semaine : les sept prochains jours d'un coup d'œil, pour toutes les listes ou une seule. Faites glisser une tâche vers un autre jour ou déplacez-la depuis son menu.
- Qui fait quoi : combien de tâches chacun a faites cette semaine, la semaine dernière ou en un mois. Touchez la ligne « Faites cette semaine ».
- Absences : indiquez jusqu'à quel jour quelqu'un est absent. Le tour de rôle saute cette personne, et vous pouvez confier ses tâches à quelqu'un d'autre.
- RustDo vous prévient quand quelqu'un vous confie une tâche ou quand c'est votre tour, même fermé (Android vérifie environ toutes les 15 minutes). Cela se désactive dans les Paramètres, sous Rappels.
- Résumé du matin : un message avec ce qui est prévu aujourd'hui, à l'heure choisie dans les Paramètres, sous Rappels.

### Améliorations
- Les listes partagées et Synchroniser mes appareils se mettent à jour en une ou deux secondes tant que RustDo est ouvert, au lieu de 30 au plus. Avec votre propre RustDo Hub, cela reste 30 secondes.
- Le widget Android et Home Assistant montrent les listes de courses avec les quantités et sautent les absents quand une tâche change de main.
- Mettez à jour tous vos appareils : les versions antérieures à 0.7.16 peuvent perdre les nouveaux réglages des listes.

## 0.7.16 - 2026-12-31

### Nouveautés
- Modèles de listes : enregistrez une liste comme modèle (clic droit, ou appui long sur un téléphone) et créez de nouvelles copies avec 📋 à côté de + Nouvelle liste. Les tâches, sous-tâches, notes et personnes sont reprises, pas les dates. Bagages et Des invités arrivent sont prêts à l'emploi.

### Améliorations
- Préparation de nouveaux types de listes : les réglages de liste d'un RustDo plus récent sont conservés quand une liste est synchronisée ou renommée ici. Mettez à jour tous vos appareils avant la prochaine grande version.

## 0.7.15 - 2026-12-31

### Corrections
- Synchroniser mes appareils : RustDo cherchait des changements toutes les 2 secondes tant qu'il était ouvert, au lieu de toutes les 30. Il attend maintenant comme prévu, ce qui économise la batterie et les données. Vos propres changements se synchronisent toujours en quelques secondes.

## 0.7.14 - 2026-12-30

### Corrections
- Téléphones et tablettes Android : le clavier à l'écran ne cache plus ce que vous écrivez. Les pages, les boîtes de dialogue, les menus et les notes se déplacent pour que le champ de texte reste visible, aussi en mode paysage.

## 0.7.13 - 2026-12-27

### Nouveautés
- Tâches ménagères : masquez les tâches répétées jusqu'à l'approche de leur échéance. Touchez 📅 et, sous 🔁, choisissez combien de jours avant (sur cet appareil uniquement) ; chaque tâche peut avoir le sien dans ses détails. Le widget Android en tient compte aussi.

### Améliorations
- Tâches ménagères : le filtre par jour est un petit bouton 📅 à côté des personnes, pour que plus de tâches tiennent sur l'écran d'un téléphone.

### Corrections
- Widget Android : cocher une tâche répétée quand RustDo est fermé respecte maintenant « Chacun son tour » et « Compter à partir de sa réalisation » et note qui l'a faite, comme dans l'appli.

## 0.7.12 - 2026-12-27

### Améliorations
- Foyer : un bouton « Rejoindre un foyer… » et, sous votre code, les étapes pour l'autre personne. Pour un foyer sur votre propre RustDo Hub, son adresse est aussi affichée, car il faut les deux.
- Foyer : passez-le de votre propre RustDo Hub au Partage RustDo avec un bouton ; ses listes suivent. Un lien suffit alors aux autres, et cela marche aussi hors de la maison.
- À la création d'un foyer, vous choisissez où le garder si vous utilisez votre propre RustDo Hub.

### Corrections
- Foyer sur un RustDo Hub antérieur à 0.7.8 : les listes n'arrivaient jamais chez les autres, sans rien signaler. RustDo vous dit maintenant de mettre le hub à jour, et les listes suivent toutes seules.
- Quand une liste passe à un nouveau code, les autres appareils ne ramènent plus d'anciennes versions de ses tâches.

## 0.7.11 - 2026-12-27

### Nouveautés
- Tâches ménagères : affichez seulement les tâches d'un jour, pour qu'une longue liste pèse moins. Choisissez Aujourd'hui, Demain, un jour de la semaine, les 7 prochains jours ou Sans date à côté de 📅. C'est pour cet appareil uniquement : les autres gardent leur propre vue.

### Corrections
- Répétition certains jours : les sept jours tiennent sur l'écran d'un téléphone (samedi et dimanche étaient coupés).

## 0.7.10 - 2026-12-27

### Corrections
- Widget Android : sous Android 16 (téléphones Pixel), le titre change avec la liste quand vous faites défiler avec ‹ et ›, et après avoir choisi ce qu'affiche le widget.

## 0.7.9 - 2026-12-26

### Améliorations
- L'aide est plus facile à trouver : un bouton ❓ en haut du panneau latéral, à côté des Paramètres.
- Widget Android : boutons ‹ et › plus grands.

### Corrections
- Widget Android : le titre change avec la liste quand vous faites défiler avec ‹ et ›, y compris sur les écrans d'accueil qui gardaient l'ancien.

## 0.7.8 - 2026-12-26

### Nouveautés
- Foyer : partagez plusieurs listes avec les personnes qui vivent avec vous, et les nouvelles listes (les courses, par exemple) apparaissent toutes seules chez elles. Créez-le dans les Paramètres, sous Partage familial, et envoyez-leur le code.
- Aide : de courts guides sur tout RustDo (premiers pas, tâches ménagères, répétitions, partage, widgets, sauvegardes et plus), avec une recherche. Ouvrez Aide en bas du panneau latéral, dans les Paramètres, ou avec F1.
- Répétition : une tâche hebdomadaire peut se répéter certains jours, comme la lessive chaque lundi et jeudi. Choisissez Chaque semaine, puis touchez les jours sous « Ces jours-là » (aussi avec « Toutes les 2 semaines »).
- Widget Android : ‹ et › à côté du titre font défiler Ma journée, Important et vos listes, directement sur l'écran d'accueil.

### Corrections
- Android : maintenir la touche Retour arrière du clavier à l'écran continue d'effacer, au lieu de s'arrêter après une lettre.

## 0.7.7 - 2026-12-24

### Nouveautés
- Tâches ménagères : une sous-tâche peut aussi avoir plusieurs personnes : cochez chacune dans son menu 👤 Qui (il reste ouvert pendant que vous choisissez). Avec Chacun son tour, tout le monde passe ensemble au suivant.

### Améliorations
- Tâches ménagères : cocher la tâche ou la sous-tâche de quelqu'un d'autre la lui attribue (« Fait par Kim » et le compte de Kim cette semaine), et non au téléphone sur lequel elle a été cochée. Une tâche partagée compte pour chacun ; une tâche pour n'importe qui compte toujours pour vous.

## 0.7.6 - 2026-12-24

### Nouveautés
- Tâches ménagères : choisissez qui fait une tâche directement depuis son menu (clic droit, ou appui long sur un téléphone) : 👤 Qui, sans ouvrir ses détails.
- Tâches ménagères : confiez une tâche à plusieurs personnes, comme « Sam et Alex ». Elle apparaît dans « Les miennes » de chacun, et avec Chacun son tour, chacun passe à la personne suivante à chaque fois.
- Tâches ménagères : les sous-tâches indiquent à qui c'est le tour ensuite quand la tâche se fait chacun son tour (« 👤 Alex 🔄 Sam »), et une sous-tâche peut rester avec la même personne : décochez 🔄 Chacun son tour dans son menu 👤 Qui.

### Corrections
- Listes partagées : renommer une liste partagée sur un téléphone pendant qu'une autre personne en fait une liste de tâches ménagères n'annule plus ce changement (les deux sont conservés).

## 0.7.5 - 2026-12-24

### Nouveautés
- Linux : RustDo se met maintenant à jour avec le Gestionnaire de mises à jour de Linux Mint et le Gestionnaire de mises à jour d'Ubuntu (et apt sous Debian et Raspberry Pi OS). Installez le .deb une fois (il ajoute désormais le dépôt de paquets de RustDo), et les nouvelles versions arrivent avec vos autres mises à jour.

### Améliorations
- Linux : le .deb indique les bibliothèques dont RustDo a besoin, pour qu'apt installe ce qui manque.

### Corrections
- Widget Android : après avoir choisi une liste, le titre du widget affiche son nom (et non « Ma journée »), et le toucher ouvre cette liste dans RustDo.

## 0.7.4 - 2026-12-23

### Corrections
- Windows : si RustDo ne peut pas utiliser la carte graphique, il essaie maintenant vraiment OpenGL ensuite (avant, il essayait deux fois la même chose), puis le rendu logiciel de Windows, qui marche dans les machines virtuelles et via le Bureau à distance sans graphismes 3D.
- Windows : réglez RUSTDO_RENDERER sur gpu, opengl ou software (ou lancez RustDo avec --software) pour choisir comment il dessine. Le journal indique désormais la méthode utilisée, et le message quand rien ne marche explique quoi faire dans une machine virtuelle.

## 0.7.3 - 2026-12-23

### Corrections
- Windows : RustDo s'ouvre de nouveau dans les machines virtuelles, via le Bureau à distance (par exemple FreeRDP) et sur les PC sans pilote graphique. Il utilise maintenant le rendu logiciel de Windows au lieu de s'arrêter avec « no suitable adapter found », et si la façon dont il s'est ouvert la dernière fois ne marche plus, il essaie l'autre.

## 0.7.2 - 2026-12-23

### Améliorations
- Accessibilité : le texte, les liens et les boutons sont plus lisibles, avec un contraste conforme à WCAG AA dans le thème clair comme dans le sombre.
- Accessibilité : Paramètres › Apparence › Taille du texte agrandit tout, jusqu’à 200 %, sur toutes les plateformes (Android compris).
- Accessibilité : les lecteurs d’écran sous Windows et Linux (Narrateur, NVDA, Orca) entendent désormais le nom des tâches, de leurs cases et étoiles, des sous-tâches et des boutons à icône comme ✖ Fermer, au lieu de symboles. L’application web peut lire à voix haute chaque bouton atteint avec Tab (Paramètres › Apparence › Lire à voix haute).
- Site web : une déclaration d’accessibilité (rustdo.app/accessibility.html, aussi dans Paramètres › À propos), et le site peut être zoomé.

## 0.7.1 - 2026-12-23

### Améliorations
- Les sous-tâches d'une liste de tâches ménagères peuvent aussi être confiées à quelqu'un : cliquez sur le 👤 à côté d'une sous-tâche dans les détails (ou clic droit dans la liste › 👤 Qui). Les sous-tâches cochées indiquent qui les a faites et comptent dans le 🏆 de la semaine, Les miennes montre aussi les tâches avec une sous-tâche à vous, et avec 🔄 Chacun son tour chaque sous-tâche passe à la personne suivante. Toutes les personnes qui partagent la liste ont besoin de la 0.7.1.

## 0.7.0 - 2026-12-22

### Nouveautés
- Tâches ménagères : faites un clic droit sur une liste (ou un appui long) et choisissez Utiliser comme tâches ménagères. Chaque tâche peut être confiée à quelqu'un (👤 Qui, dans ses détails), indique quand et par qui elle a été faite la dernière fois, et Tout le monde / Les miennes / un nom en haut choisit les tâches de qui vous voyez.
- Chacun son tour (🔄) : quand une tâche répétée est faite, la prochaine fois revient à la personne suivante, comme les poubelles une semaine sur deux.
- Répéter à partir de sa réalisation : une tâche répétée peut compter à partir du jour où vous l'avez faite plutôt que de son échéance (aspirateur passé vendredi, tous les 3 jours : de nouveau prévu lundi).
- Une liste de tâches ménagères compte qui en a fait combien cette semaine (🏆), et les tâches en retard ressortent en rouge.
- Paramètres : Votre nom dans les tâches ménagères. Toutes les personnes qui partagent une liste de tâches ménagères doivent avoir RustDo 0.7.0 ou plus récent, pour que les noms et les tours ne se perdent pas.

## 0.6.10 - 2026-12-20

### Améliorations
- Téléphones : dans une liste, Trier est maintenant un petit bouton ↕, donc le bouton 📌 Épingler à côté n'est plus caché dessous.
- Android : préparation d'une future publication sur Google Play. Rien ne change pour l'application de GitHub, qui continue de se mettre à jour toute seule.

## 0.6.9 - 2026-12-16

### Nouveautés
- Les émojis ressemblent maintenant à ceux de vos autres applis : en couleur, avec les émojis de votre appareil (Windows ou Android), y compris les plus récents, les drapeaux, les teintes de peau et les familles. Avant, RustDo avait son propre petit jeu en noir et blanc, et beaucoup d'émojis s'affichaient comme des carrés vides.
- Windows : 😀 à côté de « Ajouter une tâche » et 😀 Émoji… dans le menu du clic droit de chaque champ de texte ouvrent le panneau d'émojis de Windows (Win + . marche aussi).
- Android : les claviers comme Gboard affichent maintenant leur touche émojis quand vous écrivez dans RustDo.

## 0.6.8 - 2026-12-12

### Nouveautés
- Les sous-tâches peuvent être réordonnées : faites-en glisser une par sa poignée ☰, dans la liste ou dans le volet de détails, ou faites un clic droit (appui long sur téléphone) et choisissez Monter ou Descendre.
- Modifiez une sous-tâche directement dans la liste : cliquez (ou touchez) son texte, modifiez-le et appuyez sur Entrée ou cliquez ailleurs ; Échap annule. Pour la cocher, c'est maintenant le cercle, et le menu du clic droit propose aussi Modifier et Supprimer la sous-tâche.

## 0.6.7 - 2026-12-06

### Nouveautés
- Partagez un pense-bête avec quelqu'un : 👥 Partager… dans le menu 🎨 de la note donne un code et un lien. L'autre personne ouvre le lien (ou rejoint une liste partagée avec le code) et obtient sa propre copie ; les modifications du texte, de la liste de contrôle et des couleurs apparaissent pour vous deux. Chiffré de bout en bout, comme les listes partagées. Les notes partagées affichent 👥 et ont leur propre filtre 👥 Partagées, et leur propre titre quand elles sont groupées.
- Pense-bêtes : ✔ Tâche ou liste dans le menu 🎨 transforme une note en tâche (une liste de contrôle devient ses sous-tâches) ou en liste nommée d'après la première ligne, avec une tâche pour chaque autre ligne ou élément. Copier comme tâche ou Copier comme liste fait de même et garde la note.
- Pense-bêtes sur grand écran : ☰ Grouper par section (à côté des filtres) affiche vos notes sous 📍 Épinglées, chaque section et Autres notes, comme sur un téléphone. Désactivez-le pour retrouver votre propre disposition. Les filtres apparaissent maintenant dès que vous avez une section ou une note épinglée, avec Autres notes pour les notes sans section.

### Corrections
- Android : le clavier propose maintenant des suggestions de mots, corrige automatiquement et permet la saisie gestuelle dans les champs de texte de RustDo. Avant, RustDo recevait la saisie touche par touche, et le clavier ne voyait pas les mots.

## 0.6.6 - 2026-12-06

### Corrections
- Android : le défilement dans un long pense-bête est maintenant fluide. Faites glisser le texte de la note pour la faire défiler (avant, cela sélectionnait le texte et la note sautait) ; touchez pour écrire à l'endroit touché.
- Supprimer un pense-bête : Supprimer et Annuler apparaissent maintenant dans la barre du haut de la note, là où vous avez cliqué sur 🗑 (ou le menu), au lieu de l'autre côté de la note. Un double-clic rapide sur 🗑 demande seulement, sans supprimer.

## 0.6.5 - 2026-12-05

### Nouveautés
- Android : RustDo peut maintenant se mettre à jour tout seul (l'APK de GitHub). Quand une nouvelle version sort, il la télécharge et l'installe quand vous quittez l'application, pour qu'elle soit à jour la prochaine fois que vous l'ouvrez. Ou touchez Installer maintenant dans le bandeau.
- La première fois, Android vous demande d'autoriser RustDo à installer des applications, et une fois de confirmer la mise à jour. Ensuite (Android 12 et plus), les mises à jour s'installent sans rien demander. Désactivez-le dans Paramètres › À propos › Installer les mises à jour automatiquement.
- Chaque téléchargement est vérifié avec la somme de contrôle publiée par GitHub, et Android ne l'accepte que s'il est signé comme votre application. La version Google Play ne le fait pas : Google Play la met à jour.

## 0.6.4 - 2026-12-05

### Nouveautés
- Cherchez dans vos pense-bêtes : la page des pense-bêtes a un champ de recherche (Ctrl+F sur cette page). Il trouve les notes par leur texte, les éléments de liste ou la section, n'affiche que celles-là (côte à côte sur un mur large ; votre disposition revient quand vous effacez la recherche) et cherche aussi dans les Archives.
- La recherche en haut de la barre latérale trouve maintenant aussi les pense-bêtes : les notes correspondantes s'affichent sous les tâches, avec la ligne trouvée. Cliquez sur l'une d'elles pour l'ouvrir sur la page des pense-bêtes.
- Listes épinglées : faites glisser une tâche vers le haut ou le bas sur la carte (sur le mur ou sur le bureau) pour réordonner la liste. La liste passe à « Mon ordre », comme en faisant glisser dans la liste des tâches.
- Les notes et listes épinglées sur le bureau peuvent être transparentes : ⚙ (ou 🎨) › Transparence laisse voir le bureau à travers le papier, le texte reste opaque.
- Clic droit (ou appui long) sur n'importe quel champ de texte : Couper, Copier, Coller et Tout sélectionner.

## 0.6.3 - 2026-12-04

### Nouveautés
- En désactivant, vous pouvez maintenant aussi supprimer vos données du service. Paramètres › Synchroniser mes appareils › Désactiver… propose une case pour supprimer aussi tout du Partage RustDo (ou de votre hub). Partager la liste › Arrêter la synchro sur cet appareil… en propose une pour supprimer la liste pour tous ses membres. Vos tâches et notes restent toujours sur votre appareil.
- La politique de confidentialité est liée en bas de la barre latérale, dans Paramètres › À propos et dans les fenêtres Partager la liste et Activer la synchronisation, sur toutes les plateformes.
- La version web affiche un petit encadré « RustDo existe aussi en app » avec les téléchargements pour Windows (Microsoft Store ou .exe), Android et Linux. Fermez-le et il ne revient pas.
- Un bouton « Signaler un bug ou une idée » sous celui de Discord ouvre GitHub Issues, pour les bugs et les demandes.

### Améliorations
- Le bouton Discord dit maintenant simplement « Rejoignez le Discord de RustDo ! ».
- La politique de confidentialité explique plus clairement ce que stocke le Partage RustDo, où, combien de temps et comment le supprimer.

## 0.6.2 - 2026-12-04

### Nouveautés
- Codes QR : le code d'une liste partagée et votre clé de synchronisation peuvent s'afficher en code QR (Partager la liste, ou Paramètres › Synchroniser mes appareils › Clé de synchronisation). Scannez-le avec l'appareil photo d'un téléphone et RustDo s'ouvre avec le code déjà rempli, sans taper 24 caractères.
- Nouveau code : si le code ou le lien d'une liste partagée est arrivé chez la mauvaise personne, Partager la liste › Nouveau code en crée un autre et l'ancien ne fonctionne plus pour personne. Paramètres › Synchroniser mes appareils › Nouvelle clé de synchronisation fait de même pour votre clé, par exemple si un appareil a été perdu.
- Android : les liens RustDo (rustdo.app/join et rustdo.app/sync) s'ouvrent dans l'application si elle est installée, plutôt que dans le navigateur.

### Améliorations
- RustDo vérifie les changements de vos autres appareils toutes les 2 minutes quand sa fenêtre est en arrière-plan (toutes les 30 secondes quand vous l'utilisez), et tout de suite quand vous y revenez. Vos propres changements partent toujours en quelques secondes.

## 0.6.1 - 2026-12-04

### Nouveautés
- Synchroniser mes appareils fonctionne aussi avec le Partage RustDo : aucun hub à faire tourner. Activez la synchronisation dans Paramètres et choisissez le Partage RustDo (c'est le choix par défaut). Vos listes, tâches, pense-bêtes, réglages et images de fond sont chiffrés de bout en bout avec votre clé de synchronisation avant de quitter l'appareil ; RustDo ne peut pas les lire.
- Vous synchronisez déjà via votre propre hub ? Paramètres › Synchroniser mes appareils › Passer au Partage RustDo vous donne une nouvelle clé de synchronisation chiffrée pour vos autres appareils. Ou continuez avec votre hub : il reste un choix.
- Home Assistant : se connecte aussi au Partage RustDo (l'adresse est déjà remplie), avec votre clé de synchronisation de 24 caractères.

### Corrections
- Téléphones (Android et web) : les fenêtres au titre long, comme Comment fonctionnent la synchronisation et le partage, dépassaient des deux côtés de l'écran.

### Améliorations
- Comment fonctionnent la synchronisation et le partage présente d'abord le Partage RustDo, puis votre propre hub pour tout garder à la maison.

## 0.6.0 - 2026-12-04

### Nouveautés
- Partage RustDo : partagez une liste avec votre famille et vos amis sans rien faire tourner vous-même. Choisissez Partager la liste, et envoyez le code ou le lien obtenu ; cela marche partout, pas seulement sur le wifi de la maison. C'est gratuit.
- Les listes partagées sont chiffrées de bout en bout : elles sont verrouillées sur vos appareils avant d'être envoyées, et le code en est la clé. Le Partage RustDo (et un RustDo Hub 0.6 ou plus récent) ne peut lire ni le nom d'une liste ni ses tâches.
- Rejoignez une liste en saisissant son code ou en collant son lien. Un lien ouvre l'application web avec le code déjà rempli.
- Les listes déjà partagées via votre propre hub peuvent passer au Partage RustDo (Partager la liste › Passer au Partage RustDo), ou rester où elles sont.
- Home Assistant : lit et modifie aussi les listes partagées chiffrées.

### Améliorations
- Votre propre RustDo Hub reste disponible : choisissez Mon propre RustDo Hub au moment de partager. Les listes déjà partagées gardent leurs codes et se synchronisent comme toujours, y compris avec les personnes qui n'ont pas encore mis à jour. Une personne avec un RustDo plus ancien ne peut pas rejoindre une nouvelle liste chiffrée : demandez-lui de mettre à jour.

## 0.5.8 - 2026-12-01

### Nouveautés
- Déplacez une tâche vers une autre liste : faites un clic droit dessus (ou un appui long sur un téléphone) et choisissez Déplacer vers la liste. Sur un ordinateur, vous pouvez aussi faire glisser une tâche sur une liste de la barre latérale. Elle arrive en haut de cette liste, et Annuler la remet en place.

## 0.5.7 - 2026-11-30

### Corrections
- Windows et Linux : les pense-bêtes s'ouvraient d'eux-mêmes sur le bureau, parfois tous à la fois, ce qui pouvait ralentir l'ordinateur. Toutes les notes sont maintenant retirées du bureau une fois ; seules celles que vous y placez avec 🖥 y apparaissent désormais.
- Après avoir fermé des fenêtres de notes, cliquer sur 🖥 sur une autre note pouvait rouvrir toutes celles fermées. La fenêtre principale de RustDo et son assistant en arrière-plan fusionnent maintenant leurs modifications au lieu de les écraser.
- Après une mise à jour, un assistant en arrière-plan qui tourne encore avec l'ancienne version est redémarré, pour qu'il n'affiche plus les notes à l'ancienne.

## 0.5.6 - 2026-11-29

### Nouveautés
- Windows et Linux : vos pense-bêtes sont désormais sur un mur dans la fenêtre RustDo, comme dans l'application web, avec repli, sections et notes épinglées. Pour garder une note sur votre bureau dans sa propre fenêtre, cliquez sur son 🖥 ; un nouveau clic (ou fermer la fenêtre) l'en retire. Les notes ne vont jamais sur le bureau d'elles-mêmes : ni les nouvelles, ni les importées, ni celles de vos autres appareils. Les notes qui étaient sur votre bureau y restent, à leur place.
- Pense-bêtes › Plus › Tout retirer du bureau ferme toutes les fenêtres de notes d'un coup.

### Corrections
- Sur le mur, le bouton de suppression d'une note (ou un autre bouton) demandait parfois un second clic ou agissait sur la note voisine.
- Une nouvelle note sur le mur pouvait apparaître sous les notes épinglées. La note que vous venez de créer ou de cliquer est maintenant toujours au-dessus.

## 0.5.5 - 2026-11-29

### Nouveautés
- Android, web et Linux : Importer depuis Microsoft Pense-bêtes (Pense-bêtes › Plus). Pense-bêtes garde ses notes sur un PC Windows, donc un court guide explique les deux façons : importer dans RustDo sur ce PC et laisser Synchroniser mes appareils les apporter, ou copier son fichier de notes (plum.sqlite) sur cet appareil et le choisir.
- Repliez aussi les notes sur le mur (l'application web et le mur dans la fenêtre RustDo) : la flèche à gauche de la barre du haut d'une note, ou un double-clic sur la barre, la replie sur sa première ligne. Cela marche aussi pour les listes épinglées.

### Corrections
- Après un import sur le mur, le message ne vous demande plus d'afficher des notes déjà visibles.

## 0.5.4 - 2026-11-29

### Nouveautés
- Windows et Linux : choisissez où vivent les pense-bêtes (Paramètres › Apparence › Pense-bêtes) : sur le bureau, chacun dans sa fenêtre, ou sur un mur dans la fenêtre RustDo, comme dans l'application web.
- Repliez une fenêtre de pense-bête ou de liste épinglée sur sa barre de titre avec la flèche à gauche de sa barre de titre (ou d'un double-clic sur la barre de titre) ; la flèche la rouvre. Sur le téléphone et le web, touchez un titre comme 📍 Épinglées ou une section pour replier ses notes.
- L'import depuis Microsoft Pense-bêtes commence maintenant par un petit guide : comment s'assurer que vos notes sont sur le PC, si Pense-bêtes a été trouvé, l'import depuis un autre PC et ce qui est repris.

### Corrections
- Windows : un nouveau pense-bête créé dans la fenêtre RustDo s'ouvrait derrière elle. Il passe maintenant au premier plan, prêt pour la saisie.
- Les notes créées sur vos autres appareils ne s'ouvrent plus toutes en même temps en fenêtres : quand beaucoup arrivent ensemble (comme un import Google Keep sur votre téléphone), elles restent masquées et RustDo vous dit combien sont arrivées. Désactivez « Ouvrir les notes créées sur mes autres appareils » pour toutes les garder masquées.

## 0.5.3 - 2026-11-29

### Améliorations
- Téléphones et tablettes (application Android et application web) : après un geste rapide, la liste continue de défiler et ralentit progressivement, au lieu de s'arrêter dès que vous levez le doigt. Les longues listes et la colonne de pense-bêtes se parcourent bien plus vite.

## 0.5.2 - 2026-11-28

### Nouveautés
- Android : importez aussi vos notes Google Keep (Pense-bêtes › Plus › Importer depuis Google Keep). Choisissez le zip Takeout dans le sélecteur de fichiers d'Android ; inutile de le décompresser.
- Android : Restaurer depuis une sauvegarde… choisit le fichier avec le sélecteur de fichiers d'Android (coller une sauvegarde fonctionne toujours), et l'import depuis Microsoft To Do peut aussi utiliser un fichier d'export.

## 0.5.1 - 2026-11-28

### Nouveautés
- Android : Paramètres › À propos › Copier les infos de diagnostic, avec le journal récent de RustDo (y compris d'avant sa dernière fermeture), à joindre à un signalement.

### Corrections
- Android : Paramètres › Rappels était vide. On y trouve maintenant « Me notifier des rappels », et RustDo indique quand Android n'autorise pas ses notifications ou les heures exactes des rappels, avec un bouton pour les autoriser.
- Android : juste après la mise à jour vers 0.5.0, RustDo pouvait rester bloqué sur son écran de démarrage jusqu'à un arrêt forcé. RustDo en fait moins au démarrage : il demande l'autorisation de notifier la première fois que vous ajoutez un rappel (ou depuis Paramètres › Rappels), et le widget et les rappels se mettent à jour en arrière-plan. Si cela se reproduit, forcez l'arrêt de RustDo, rouvrez-le et envoyez les infos de diagnostic (Paramètres › À propos).

## 0.5.0 - 2026-11-28

### Nouveautés
- Listes épinglées : 📌 dans l'en-tête d'une liste (ou Épingler la liste par clic droit) affiche la liste sous forme de carte. Sous Windows et Linux, c'est une petite fenêtre sur votre bureau ; sur le web et Android, elle se trouve sur votre mur de pense-bêtes. Cochez, marquez et ajoutez des tâches directement.
- Pense-bêtes : sections (Courses, Technique, …), épingler une note en haut et filtrer par section. Les notes peuvent être des listes de contrôle, et vous pouvez transformer une note en tâche ou une tâche en note. Archivez les notes terminées et récupérez-les plus tard.
- Importez vos notes Google Keep depuis un export Google Takeout (Pense-bêtes › Plus › Importer depuis Google Keep). Les listes de contrôle, couleurs, notes épinglées, libellés et notes archivées sont repris.
- Windows : importez les notes de Microsoft Pense-bêtes de votre PC (Pense-bêtes › Plus).
- Balayage sur téléphones et tablettes : balayez une tâche vers la droite pour la terminer ou vers la gauche pour la supprimer, et balayez un pense-bête pour l'archiver. Chaque balayage peut être annulé.
- Les paramètres s'ouvrent dans un panneau à côté de vos tâches, avec des onglets : Apparence, Rappels, Synchronisation et partage, Sauvegardes et À propos.
- L'application web peut aussi partager des listes avec votre famille (le hub y a besoin d'une adresse https://).
- Home Assistant : vos listes RustDo comme listes de tâches Home Assistant, pour les tableaux de bord, la voix et les automatisations. Installez l'intégration RustDo avec HACS (voir docs/home-assistant.md).
- Android : un widget pour l'écran d'accueil avec Ma journée, Important ou une de vos listes, pour cocher des tâches sans ouvrir RustDo.
- Android : les rappels arrivent en notifications même quand RustDo est fermé.

### Améliorations
- Android : les images se choisissent avec le sélecteur de photos d'Android, RustDo ne demande donc plus l'accès à vos photos.
- Android : conçu pour Android 16 et prêt pour Google Play.

## 0.4.15 - 2026-11-28

### Nouveautés
- Répéter toutes les 2 semaines, ou à tout autre intervalle : tous les 14 jours, tous les 3 mois, tous les 2 ans. Choisissez « Toutes les 2 semaines » sous Répéter, ou Tous les jours, Toutes les semaines, Tous les mois ou Tous les ans et réglez le nombre dans « Tous les [N] » en dessous. La tâche affiche « 🔁 Toutes les 2 semaines ».
- L'import de Microsoft To Do conserve ces intervalles (avant, une tâche toutes les 2 semaines devenait hebdomadaire).
- Sur un appareil encore sur une ancienne version de RustDo, ces tâches se répètent à l'intervalle simple (hebdomadaire, mensuel, …) jusqu'à sa mise à jour.

## 0.4.14 - 2026-11-28

### Corrections
- Android : dans les dialogues comme Activer la synchronisation, le clavier s'ouvrait et se fermait encore sans arrêt. À l'ouverture du clavier, le dialogue était reconstruit pour défiler, ce qui désélectionnait le champ et refermait le clavier. Les dialogues remontent maintenant simplement au-dessus du clavier, et le champ reste sélectionné. La même chose pouvait arriver avec « + Nouvelle liste » sur une tablette en paysage.

## 0.4.13 - 2026-11-28

### Corrections
- App Android et app web sur téléphones et tablettes : taper dans un champ bas sur l'écran (« + Nouvelle liste », les champs de synchronisation et de partage) faisait s'ouvrir et se fermer le clavier sans arrêt, et la page sautait. Le clavier cachait le champ, ce qui le fermait, ce qui découvrait le champ, ce qui le rouvrait. Le clavier reste maintenant ouvert tant qu'un champ est sélectionné, et le champ remonte au-dessus du clavier.
- Android : la page ne suit plus les mesures de hauteur du clavier qui alternent entre deux valeurs pendant son apparition.

## 0.4.12 - 2026-11-28

### Corrections
- Téléphones Android : depuis la 0.4.11, des fenêtres comme Nouveautés étaient tassées contre le bord de l'écran et sans bouton Fermer, car la barre de navigation était prise pour le clavier. Elles s'affichent de nouveau comme avant, et remontent toujours au-dessus du clavier quand il est ouvert.

## 0.4.11 - 2026-11-28

### Corrections
- Tablettes et téléphones : le clavier à l'écran pouvait cacher le champ où vous tapiez (par exemple pour activer la synchronisation). Les dialogues se placent maintenant dans l'espace au-dessus du clavier et y défilent, et l'app web se réduit au-dessus du clavier au lieu de passer dessous.
- Tablettes en paysage (app Android et app web) : le menu ne défilait pas jusqu'à Nouvelle liste, Importer, Notes adhésives et le bas du menu. Sur les écrans bas, tout le menu défile maintenant.

## 0.4.10 - 2026-11-28

### Corrections
- Android : la copie n'atteignait pas le presse-papiers du téléphone, donc une clé de synchronisation, un code de partage, une liste ou une sauvegarde copiés ne pouvaient pas être collés dans d'autres apps. Chaque bouton Copier utilise maintenant le presse-papiers d'Android et affiche « ✔ Copié » un instant.
- Les champs adresse du hub, clé de synchronisation et code de partage ont un bouton 📋 Coller, et Coller par clic droit (ou appui long), sous Windows, Linux, Android et sur le web, pour y mettre directement une clé copiée ailleurs.

## 0.4.9 - 2026-11-28

### Améliorations
- Téléphones : rangez les notes adhésives dans votre ordre avec la poignée ☰ de chaque note. L'ordre est synchronisé avec vos autres téléphones (sur les écrans plus larges, les notes se placent toujours librement sur le mur).
- Quand vous faites glisser une tâche ou une note près du haut ou du bas de l'écran, la liste défile avec, pour l'amener n'importe où dans une longue liste.
- Windows et Linux : l'icône RustDo de la zone de notification s'affiche désormais dès que RustDo tourne en arrière-plan, même seulement pour les rappels. Son menu propose « Quitter complètement RustDo », qui ferme aussi la fenêtre.
- Windows : Paramètres › Arrière-plan propose « Me rappeler même quand RustDo est fermé ». Désactivez-le avec les notes en arrière-plan, et fermer RustDo le ferme complètement.
- La première fois que vous fermez la fenêtre alors que RustDo reste dans la zone de notification, il vous le signale, avec un bouton pour quitter complètement. Paramètres › Arrière-plan propose aussi « Quitter complètement RustDo ».
- Version Microsoft Store : tant que la fenêtre est fermée, RustDo installe lui-même une mise à jour Store en attente puis redémarre, au lieu de la bloquer depuis la zone de notification.
- La poignée ☰ pour déplacer les tâches s'affiche maintenant sur téléphones et tablettes quel que soit le tri ; déplacer une tâche passe tout seul en « Mon ordre ».
- Après l'ajout d'une tâche, son champ « Ajouter une sous-tâche » s'ouvre juste en dessous (et non en haut de la liste). Ajoutez une autre tâche et le champ passe à celle-ci ; ✖ le ferme.

### Corrections
- La page d'une liste affiche maintenant la même icône que dans le menu (🏠 pour Tâches, 👥 pour les listes partagées, 📋 pour vos listes, 📚 pour Tout) au lieu de ☰, qui ressemblait au bouton du menu.
- Téléphones et tablettes : faire glisser une tâche vers le bas par sa poignée ☰ en haut de la liste déclenchait « tirer pour actualiser » au lieu de déplacer la tâche.

## 0.4.8 - 2026-11-27

### Corrections
- La page des notes adhésives commence maintenant comme les autres : ☰ (sur téléphone), le titre, puis « + Nouvelle note » et un menu « Plus » (sauvegarder, restaurer, ranger), le tout sur une ligne.
- Téléphones et tablettes : les tâches se déplacent maintenant à la main dans votre ordre. En « Mon ordre », chaque tâche a une poignée ☰ : faites-la glisser vers le haut ou le bas (glisser ailleurs sur la tâche fait toujours défiler la liste).
- Téléphones et tablettes : les listes aussi se réordonnent, avec la poignée ☰ de chaque liste dans le menu.
- Sur téléphones et tablettes, les notes adhésives ont un coin plus grand pour les redimensionner au doigt.

## 0.4.7 - 2026-11-27

### Nouveautés
- Rangez vos tâches dans votre propre ordre : faites glisser une tâche vers le haut ou le bas (ou clic droit ou appui long › Monter, Descendre, Placer en haut). Le tri passe au nouveau « Mon ordre », synchronisé avec vos autres appareils et les listes partagées.
- Sur téléphones et tablettes, les notes adhésives ont des boutons + / 🎨 / 🗑 plus grands, faciles à toucher.
- RustDo pour Linux sur ARM64 (Raspberry Pi de bureau, portables ARM) : .deb, .rpm, AppImage et .tar.gz.
- RustDo Hub pour Linux sans Docker : téléchargements prêts à l'emploi pour PC (x86_64) et Raspberry Pi (arm64), et un script d'installation qui configure le hub comme service lancé au démarrage de l'ordinateur.
- RustDo pour Linux existe aussi en .rpm (Fedora, openSUSE) et en .tar.gz pour toute distribution, avec un script d'installation qui ajoute RustDo au menu des applications.
- Installation pas à pas de RustDo Hub sur un NAS Synology (Container Manager), dans le guide du hub et dans « Comment fonctionnent la synchronisation et le partage » de RustDo.

### Corrections
- App web sur téléphones et tablettes Android : les lettres pouvaient paraître irrégulières, certaines coupées ou décalées (la puce graphique dessinait le texte avec trop peu de précision). Le texte est maintenant dessiné en pleine précision et reste aussi net que dans l'app Android.
- Android : dans Paramètres › Fond, le bouton « + Image… » manquait, donc impossible d'utiliser vos propres photos. Il est là maintenant et ouvre le sélecteur de photos de RustDo.
- Le texte est plus lisible sur les images de fond : les dates, les indications et les autres textes discrets ne se fondent plus dans l'image, en thème sombre comme en thème clair.

## 0.4.6 - 2026-11-27

### Nouveautés
- Images de fond : choisissez-en une pour toute l'app dans Paramètres › Fond, et donnez à chaque liste la sienne (clic droit ou appui long sur la liste › Fond…). Choisissez parmi les fonds intégrés ou votre propre image (sur Android, RustDo affiche vos photos une fois que vous l'autorisez). « Assombrir le fond » garde les tâches faciles à lire.
- Les fonds se synchronisent avec Synchroniser mes appareils, vos propres images aussi : une image choisie sur le PC apparaît aussi sur le téléphone. (Votre RustDo Hub doit être en version 0.4.6 ou ultérieure pour transporter les images.)
- Les notes adhésives peuvent aussi avoir une image : ouvrez le menu 🎨 d'une note › Image et choisissez-en une intégrée ou la vôtre. La couleur de la note la teinte pour que le texte reste lisible.
- Obtenir RustDo (dans le menu ⚙) présente toutes les façons d'avoir RustDo : Microsoft Store, l'installateur Windows, Android, Linux, l'app web et le Hub.
- Un bouton « Rejoignez la communauté RustDo sur Discord » en bas des listes, pour les idées, les bugs et l'aide.
- RustDo Hub peut fonctionner comme app Home Assistant : dans la boutique d'apps de Home Assistant, ajoutez le dépôt RustDo et installez RustDo Hub. Plus de détails dans le guide du hub.

### Corrections
- App web sur téléphones et tablettes : sur certains écrans, les lettres paraissaient tassées. « Texte net » (activé par défaut, dans le menu ⚙) fonctionne maintenant là aussi, comme dans l'app Android.
- L'image Docker de RustDo Hub fonctionne désormais quand son dossier de données appartient à root (fréquent sur les NAS et dans Home Assistant).

## 0.4.5 - 2026-11-26

### Corrections
- Android : après avoir masqué le clavier à l'écran (avec sa touche de masquage, le geste Retour ou en changeant d'application), toucher un champ de texte ne le faisait pas réapparaître. Désormais, toucher un champ ouvre toujours le clavier, et il revient quand vous retournez dans RustDo.
- « Ajouter une tâche » affiche un bouton Ajouter dès que vous tapez, pour enregistrer une tâche sans la touche Entrée du clavier.

## 0.4.4 - 2026-11-26

### Nouveautés
- Afficher la liste : une grande page facile à lire avec les tâches d'une liste et leurs notes, par exemple une liste de médicaments à montrer à votre médecin. Copiez-la en texte pour la coller dans un e-mail ou un message, ou sur ordinateur imprimez-la ou enregistrez-la en PDF. Le bouton se trouve à côté du nom de la liste, ou par clic droit (appui long) sur une liste.

### Améliorations
- Téléphones : un bouton Retour bien visible (une flèche dans un bouton arrondi) remplace le petit « < » dans le menu, les paramètres, les détails des tâches et les pense-bêtes.
- Android : le bouton et le geste Retour fonctionnent désormais dans RustDo. Retour ferme ce qui est ouvert, revient à la liste puis à Ma journée, et depuis Ma journée quitte l'application.
- Réorganisez vos listes : faites glisser une liste vers le haut ou le bas dans le menu, ou sur téléphone appuyez longuement dessus et choisissez Monter ou Descendre. Le nouvel ordre se synchronise avec vos autres appareils.
- Les nouvelles installations en allemand, espagnol ou français démarrent avec le format 24 heures, et le nom de la liste par défaut suit le changement de langue.
- Les « Nouveautés » s'affichent maintenant dans votre langue (allemand, espagnol ou français).
- RustDo Hub garde chaque jour une copie de ses données (les 14 derniers jours) dans un dossier backups à côté de hub.json.

## 0.4.3 - 2026-11-26

### Nouveautés
- RustDo parle désormais aussi espagnol et français : Paramètres › Langue propose Español et Français à côté d'English et Deutsch, et Automatique les choisit quand votre appareil les utilise. Les dates s'affichent aussi à la manière locale, par exemple « Miércoles, 25 de noviembre » et « Mercredi 25 novembre ».

## 0.4.2 - 2026-11-25

### Nouveautés
- Importez directement depuis Microsoft To Do : choisissez Importer depuis To Do dans le menu, puis Se connecter avec Microsoft. RustDo lit toutes vos listes, tâches, étapes, notes, dates d'échéance et rappels et vous montre ce qu'il va importer. Il lit seulement vos données To Do et ne les modifie jamais. Fonctionne sous Windows, Linux, Android et dans l'application web, avec les comptes Microsoft personnels et professionnels ou scolaires.
- Android peut maintenant importer depuis Microsoft To Do (en se connectant).

### Corrections
- Allemand : quelques messages longs encore en anglais sont maintenant traduits.

## 0.4.1 - 2026-11-25

### Nouveautés
- RustDo parle allemand : Paramètres › Langue propose Automatique, English et Deutsch. Automatique suit la langue de votre appareil.
- La prise en charge des langues est désormais intégrée, d'autres langues peuvent suivre.

## 0.4.0 - 2026-11-25

### Nouveautés
- Synchroniser mes appareils : gardez vos listes, tâches, pense-bêtes et réglages (thème, format de l'heure, tri) identiques sur tous vos appareils, y compris l'application web, grâce à votre propre RustDo Hub. Activez-le dans les Paramètres, sous Synchroniser mes appareils : votre premier appareil obtient une clé de synchronisation, et vos autres appareils utilisent la même adresse de hub et la même clé. Chaque appareil garde ses propres fenêtres de rappel et la position de ses pense-bêtes.
- Les listes partagées avec la famille restent séparées de votre propre synchronisation : les autres ne voient que la liste partagée, et vos autres appareils la rejoignent d'eux-mêmes.
- RustDo Hub 0.4.0 est nécessaire pour Synchroniser mes appareils (mettez à jour l'image Docker ou le hub Windows). Il permet aussi à l'application web de se connecter quand le hub a une adresse https://.
- Le guide du hub dans les Paramètres explique maintenant comment synchroniser vos propres appareils en plus du partage de listes.
