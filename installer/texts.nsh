; RG-60 : textes de l'installeur, dans les deux langues. La compilation échoue s'il en manque un.
; Les boutons et les autres textes sont ceux de NSIS. « $\r$\n » passe à la ligne.

LangString NEEDS_64_BITS ${LANG_ENGLISH} "${APP_NAME} needs 64-bit Windows 10 or 11."
LangString NEEDS_64_BITS ${LANG_FRENCH} "${APP_NAME} demande Windows 10 ou 11 en 64 bits."

LangString WELCOME_TITLE ${LANG_ENGLISH} "${APP_NAME} ${VERSION}"
LangString WELCOME_TITLE ${LANG_FRENCH} "${APP_NAME} ${VERSION}"

LangString WELCOME_TEXT ${LANG_ENGLISH} "This will install ${APP_NAME} for your account only. No administrator rights are needed.$\r$\n$\r$\nIf the app is already installed, it is updated and your settings are kept.$\r$\n$\r$\nClick Next to continue."
LangString WELCOME_TEXT ${LANG_FRENCH} "L'appli s'installe pour ton compte seulement, sans droits administrateur.$\r$\n$\r$\nSi elle est déjà installée, elle est mise à jour et tes réglages sont gardés.$\r$\n$\r$\nClique sur Suivant pour continuer."

LangString FOLDER_TEXT ${LANG_ENGLISH} "The app keeps its settings and logs in its own folder: choose one you can write to, not Program Files.$\r$\n$\r$\nTo update the app, keep the folder of the previous installation."
LangString FOLDER_TEXT ${LANG_FRENCH} "L'appli range ses réglages et son journal dans son dossier : choisis-en un où tu peux écrire, pas dans Program Files.$\r$\n$\r$\nPour mettre l'appli à jour, garde le dossier de l'installation précédente."

LangString FOLDER_NOT_EMPTY ${LANG_ENGLISH} "This folder contains other files:$\r$\n$INSTDIR$\r$\n$\r$\nChoose an empty folder, or the one where the app is already installed."
LangString FOLDER_NOT_EMPTY ${LANG_FRENCH} "Ce dossier contient d'autres fichiers :$\r$\n$INSTDIR$\r$\n$\r$\nChoisis un dossier vide, ou celui où l'appli est déjà installée."

LangString FOLDER_READ_ONLY ${LANG_ENGLISH} "This folder cannot be modified:$\r$\n$INSTDIR$\r$\n$\r$\nChoose another one, for example in your user folder."
LangString FOLDER_READ_ONLY ${LANG_FRENCH} "Impossible d'écrire dans ce dossier :$\r$\n$INSTDIR$\r$\n$\r$\nChoisis-en un autre, par exemple dans ton dossier utilisateur."

LangString CLOSE_APP ${LANG_ENGLISH} "${APP_NAME} is open. Close it, then click Retry."
LangString CLOSE_APP ${LANG_FRENCH} "${APP_NAME} est ouvert. Ferme-le, puis clique sur Réessayer."

LangString CANCELLED ${LANG_ENGLISH} "Cancelled. Nothing was changed."
LangString CANCELLED ${LANG_FRENCH} "Annulé. Rien n'a été modifié."

LangString INCOMPLETE ${LANG_ENGLISH} "Some steps failed. Close the app, then try again."
LangString INCOMPLETE ${LANG_FRENCH} "Certaines étapes ont échoué. Ferme l'appli, puis recommence."

LangString COMPONENTS_TEXT ${LANG_ENGLISH} "Choose the shortcuts to create."
LangString COMPONENTS_TEXT ${LANG_FRENCH} "Choisis les raccourcis à créer."

LangString START_MENU ${LANG_ENGLISH} "Start menu shortcut"
LangString START_MENU ${LANG_FRENCH} "Raccourci dans le menu Démarrer"

LangString DESKTOP_ICON ${LANG_ENGLISH} "Desktop shortcut"
LangString DESKTOP_ICON ${LANG_FRENCH} "Raccourci sur le bureau"

LangString FINISH_TITLE ${LANG_ENGLISH} "${APP_NAME} is installed"
LangString FINISH_TITLE ${LANG_FRENCH} "${APP_NAME} est installé"

LangString FINISH_TEXT ${LANG_ENGLISH} "To remove it later: Windows Settings, Installed apps."
LangString FINISH_TEXT ${LANG_FRENCH} "Pour le retirer plus tard : Paramètres de Windows, Applications installées."

LangString FINISH_RUN ${LANG_ENGLISH} "Start ${APP_NAME}"
LangString FINISH_RUN ${LANG_FRENCH} "Lancer ${APP_NAME}"

LangString UNINSTALL_TEXT ${LANG_ENGLISH} "${APP_NAME} will be removed from this folder. The next page lets you delete your data too."
LangString UNINSTALL_TEXT ${LANG_FRENCH} "${APP_NAME} va être retiré de ce dossier. La page suivante permet de supprimer aussi tes données."

LangString DATA_TEXT ${LANG_ENGLISH} "Check the second box to delete your data too. Otherwise it stays in the folder, and reinstalling there finds it again."
LangString DATA_TEXT ${LANG_FRENCH} "Coche la deuxième case pour supprimer aussi tes données. Sinon elles restent dans le dossier, et une réinstallation au même endroit les retrouve."

LangString DATA ${LANG_ENGLISH} "Settings, notes, saved content, logs and cache"
LangString DATA ${LANG_FRENCH} "Réglages, notes, contenu gardé, journaux et cache"
