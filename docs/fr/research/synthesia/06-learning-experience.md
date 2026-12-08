> **Langue :** **Français** · [Português (BR)](../../../pt-BR/research/synthesia/06-learning-experience.md) · [English (US)](../../../en-US/research/synthesia/06-learning-experience.md) · [繁體中文](../../../zh-TW/research/synthesia/06-learning-experience.md)

# RECON 008 — Expérience d'apprentissage de Synthesia (documentation publique)

Source prioritaire : synthesiagame.com (site officiel) et readme.html présent dans le répertoire
(`_ref\Synthesia\readme.html`, Synthesia 10.9). Le binaire a été consulté uniquement pour les noms de
composants (chaînes), sans extraction de ressources.

## Version analysée

- **Synthesia 10.9** (readme.html et le site concordent ; 10.9 de déc. 2022). 8/8 empreintes validées
  par Session Assistant (RECON 002×004).

## Modes de pratique (site officiel)

- **Melody Practice** : « Synthesia waits for you to play the correct note before moving on »
  — lecture pilotée par l'entrée de l'apprenant.
- **Practice Hands Separately** : choix de la main à travailler ; Synthesia joue le reste.
- **Recital** : présent dans le readme et comme chaîne dans le binaire — mode de représentation
  (description détaillée non récupérée du site lors de cette passe).
- **Free Play** (nouveauté majeure de la 10.9) : armure pour les accords, enregistrement plus complet,
  plusieurs instruments d'entrée, menu d'engrenage avec davantage de réglages (ex. volume de style).
- **Sheet music** : partition activable/désactivable ; navigation plein écran refondue en 10.8.
- **Labels** : étiquettes de notes sur le clavier/canal, avec marqueur animé de « note suivante » (10.9).

## Reconnaissance et évaluation

- « Immediate feedback shows how you played. Long term tracking shows how you're improving »
  (site) — retour immédiat + suivi à long terme.
- **Finger Number Hints** : « Remind yourself which finger is best using a simple one-click
  gesture » — suggestion de doigté.
- Chaînes dans le binaire : `Practice`, `Notebook`, `Recital`, `Melody` — noms de composants/modes
  cohérents (sémantique interne non vérifiée).

## Suivi de l'apprentissage

- Notebook (chaîne `Notebook`) — nom de composant ; fonctionnalités de progression à long terme
  documentées uniquement de manière générique sur le site lors de cette passe.

## Prise en charge matérielle et médias

- **Lighted Keyboard** : « See upcoming notes in melody practice right on your lighted keyboard »
  — sortie de prévisualisation des notes pour claviers lumineux (via MIDI out ; mécanisme interne NON
  observé statiquement à cette phase).
- Contenu : 150 morceaux inclus, Music Store (MIDI/extras), tout fichier MIDI ;
  **MusicXML** chargeable depuis la 10.8 (les informations musicales supplémentaires ne sont pas encore
  utilisées pour dessiner la partition, d'après le journal des modifications).
- Déblocage commercial : « Unlock for $39 $29 » (information publique produit ; mécanisme d'activation
  EXCLU de l'investigation par restriction).

## Confirmation croisée binaire ↔ documentation

- `FallingNotes`, `Melody`, `Recital`, `Practice`, `Notebook` présents dans le binaire — cohérents
  avec le vocabulaire de la documentation publique. Usage interne de chaque composant : NON VÉRIFIÉ.

## Limitations

- Les pages d'aide/support détaillées n'ont pas été collectées lors de cette passe (budget) ; le dossier
  s'appuie sur la page d'accueil et le journal des modifications du readme.
- Aucune ressource du binaire n'a été extraite ; aucune copie de contenu propriétaire n'est incluse ici.
