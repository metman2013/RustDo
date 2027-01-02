# Neuigkeiten (Deutsch)

Übersetzung von CHANGELOG.md für das Fenster „Neuigkeiten“. Gleiches Format, Abschnitte
übersetzt. Versionen, die hier fehlen, erscheinen auf Englisch.

## 0.8.1 - 2027-01-02

### Behoben
- Android: RustDo 0.8.0 schloss sich ab Android 14 gleich nach dem Öffnen, wenn du eine Liste teilst und deinen Namen eingetragen hast. Deine Listen und Aufgaben sind noch da.

## 0.8.0 - 2027-01-02

### Neu
- Einkaufslisten: Mach aus jeder Liste über ihr Menü eine. Artikel sortieren sich nach Regal, haben eine Menge („Milch 2“), kommen mit einem Tipp in den Korb und über Wieder kaufen zurück.
- Woche: die nächsten sieben Tage auf einen Blick, für alle Listen oder eine. Ziehe eine Aufgabe auf einen anderen Tag oder verschiebe sie über ihr Menü.
- Wer macht was: wie viele Aufgaben jede Person diese Woche, letzte Woche oder in einem Monat erledigt hat. Tippe auf die Zeile „Diese Woche erledigt“.
- Abwesend: Trage ein, bis wann jemand weg ist. Abwechseln überspringt diese Person, und du kannst ihre Aufgaben abgeben.
- RustDo sagt dir Bescheid, wenn dir jemand eine Aufgabe gibt oder du dran bist, auch wenn es geschlossen ist (Android sieht etwa alle 15 Minuten nach). Ausschalten kannst du das in den Einstellungen unter Erinnerungen.
- Morgenübersicht: eine Nachricht mit allem, was heute fällig ist, zu einer Uhrzeit deiner Wahl in den Einstellungen unter Erinnerungen.

### Verbessert
- Geteilte Listen und Meine Geräte synchronisieren sind nach ein, zwei Sekunden aktuell, solange RustDo geöffnet ist, statt nach bis zu 30. Mit eigenem RustDo Hub bleibt es bei 30 Sekunden.
- Das Android-Widget und Home Assistant zeigen Einkaufslisten mit Mengen und überspringen Abwesende, wenn eine Aufgabe weitergeht.
- Aktualisiere alle deine Geräte: Versionen vor 0.7.16 können die neuen Listeneinstellungen verlieren.

## 0.7.16 - 2026-12-31

### Neu
- Listenvorlagen: Speichere eine Liste als Vorlage (Rechtsklick, oder am Handy lange drücken) und starte neue Kopien mit 📋 neben + Neue Liste. Aufgaben, Teilaufgaben, Notizen und Personen kommen mit, Termine nicht. Packliste und Gäste kommen sind schon dabei.

### Verbessert
- Vorbereitung für neue Arten von Listen: Listeneinstellungen aus einem neueren RustDo bleiben jetzt erhalten, wenn eine Liste hier synchronisiert oder umbenannt wird. Aktualisiere alle deine Geräte vor der nächsten großen Version.

## 0.7.15 - 2026-12-31

### Behoben
- Meine Geräte synchronisieren: RustDo fragte alle 2 Sekunden nach Änderungen, solange es offen war, statt alle 30. Jetzt wartet es wie vorgesehen, das spart Akku und Daten. Deine eigenen Änderungen werden weiterhin in Sekunden synchronisiert.

## 0.7.14 - 2026-12-30

### Behoben
- Android-Handys und -Tablets: Die Bildschirmtastatur verdeckt nicht mehr, was du schreibst. Seiten, Dialoge, Menüs und Notizzettel rücken so, dass das Textfeld sichtbar bleibt, auch im Querformat.

## 0.7.13 - 2026-12-27

### Neu
- Haushaltslisten: Blende wiederkehrende Aufgaben aus, bis sie bald fällig sind. Tippe auf 📅 und wähle unter 🔁, wie viele Tage vorher (nur für dieses Gerät); in den Details einer Aufgabe lässt es sich eigens festlegen. Das Android-Widget richtet sich auch danach.

### Verbessert
- Haushaltslisten: Der Tagesfilter ist ein kleiner 📅-Knopf neben den Personen, so passen mehr Aufgaben auf den Handybildschirm.

### Behoben
- Android-Widget: Hakst du eine wiederkehrende Aufgabe ab, während RustDo geschlossen ist, gelten jetzt „Abwechseln“ und „Ab Erledigung zählen“ wie in der App, und sie wird gutgeschrieben.

## 0.7.12 - 2026-12-27

### Verbessert
- Haushalt: ein Knopf „Haushalt beitreten…“ und unter deinem Code die Schritte für die andere Person. Bei einem Haushalt auf deinem eigenen RustDo Hub wird auch dessen Adresse gezeigt, denn sie braucht beides.
- Haushalt: Mit einem Knopf ziehst du ihn von deinem eigenen RustDo Hub zu RustDo-Teilen um; seine Listen kommen mit. Dann genügt den anderen ein Link, und es funktioniert auch unterwegs.
- Beim Gründen eines Haushalts wählst du, wo er liegt, wenn du einen eigenen RustDo Hub nutzt.

### Behoben
- Haushalt auf einem RustDo Hub vor 0.7.8: Die Listen kamen nie bei den anderen an, ohne Hinweis. RustDo sagt dir jetzt, dass du den Hub aktualisieren sollst, und die Listen folgen von selbst.
- Zieht eine Liste auf einen neuen Code um, bringen die anderen Geräte keine alten Fassungen ihrer Aufgaben mehr zurück.

## 0.7.11 - 2026-12-27

### Neu
- Haushaltslisten: Zeige nur die Aufgaben eines Tages, damit eine lange Liste nicht so viel wirkt. Wähle neben 📅 Heute, Morgen, einen Wochentag, die nächsten 7 Tage oder Ohne Datum. Das gilt nur für dieses Gerät: Andere behalten ihre eigene Ansicht.

### Behoben
- Wiederholen an bestimmten Tagen: Alle sieben Tage passen auf den Handybildschirm (Samstag und Sonntag waren abgeschnitten).

## 0.7.10 - 2026-12-27

### Behoben
- Android-Widget: Unter Android 16 (Pixel-Handys) wechselt der Titel jetzt mit der Liste, wenn du mit ‹ und › blätterst und nachdem du gewählt hast, was das Widget zeigt.

## 0.7.9 - 2026-12-26

### Verbessert
- Die Hilfe ist leichter zu finden: ein ❓-Knopf oben in der Seitenleiste, neben den Einstellungen.
- Android-Widget: größere ‹- und ›-Knöpfe.

### Behoben
- Android-Widget: Der Titel wechselt jetzt mit der Liste, wenn du mit ‹ und › blätterst, auch auf Startbildschirmen, die den alten behielten.

## 0.7.8 - 2026-12-26

### Neu
- Haushalt: Teile mehrere Listen mit den Menschen, mit denen du zusammenlebst, und neue Listen (etwa Einkaufen) erscheinen bei ihnen von selbst. Gründe ihn in den Einstellungen unter „Mit Familie teilen“ und schicke ihnen den Code.
- Hilfe: kurze Anleitungen zu allem in RustDo (Erste Schritte, Haushaltslisten, Wiederholungen, Teilen, Widgets, Sicherungen und mehr), mit Suchfeld. Öffne Hilfe unten in der Seitenleiste, in den Einstellungen oder mit F1.
- Wiederholen: Eine wöchentliche Aufgabe kann an bestimmten Tagen wiederkehren, etwa Wäsche jeden Montag und Donnerstag. Wähle Wöchentlich und tippe die Tage unter „An diesen Tagen“ an (auch mit „Alle 2 Wochen“).
- Android-Widget: ‹ und › neben dem Titel blättern direkt auf dem Startbildschirm durch Mein Tag, Wichtig und deine Listen.

### Behoben
- Android: Wird die Rücktaste auf der Bildschirmtastatur gedrückt gehalten, löscht sie weiter, statt nach einem Buchstaben aufzuhören.

## 0.7.7 - 2026-12-24

### Neu
- Haushalt: Auch eine Unteraufgabe kann mehrere Personen haben: Hake jede in ihrem Menü 👤 Wer an (es bleibt beim Auswählen offen). Mit Abwechseln rücken alle zusammen weiter.

### Verbessert
- Haushalt: Hakst du die Aufgabe oder Unteraufgabe einer anderen Person ab, wird sie ihr gutgeschrieben („Erledigt von Kim“ und Kims Zähler dieser Woche), nicht dem Handy, auf dem sie abgehakt wurde. Eine geteilte Aufgabe zählt für alle darauf; eine Aufgabe für jeden zählt weiter für dich.

## 0.7.6 - 2026-12-24

### Neu
- Haushalt: Wähle direkt im Menü einer Aufgabe (Rechtsklick oder auf dem Handy lange drücken), wer sie macht: 👤 Wer, ohne die Details zu öffnen.
- Haushalt: Gib eine Aufgabe mehreren Personen, etwa „Sam und Alex“. Sie erscheint bei jeder Person unter „Meine“, und mit Abwechseln rückt jedes Mal jeder auf die nächste Person weiter.
- Haushalt: Unteraufgaben zeigen, wer als Nächstes dran ist, wenn die Aufgabe abwechselt („👤 Alex 🔄 Sam“), und eine Unteraufgabe kann bei derselben Person bleiben: 🔄 Abwechseln in ihrem Menü 👤 Wer abwählen.

### Behoben
- Geteilte Listen: Wird eine geteilte Liste auf einem Handy umbenannt, während jemand anderes sie zur Haushaltsliste macht, wird das nicht mehr zurückgesetzt (beide Änderungen bleiben).

## 0.7.5 - 2026-12-24

### Neu
- Linux: RustDo wird jetzt über die Aktualisierungsverwaltung von Linux Mint und die Softwareaktualisierung von Ubuntu aktualisiert (und mit apt unter Debian und Raspberry Pi OS). Installiere das .deb einmal (ab jetzt fügt es RustDos Paketquelle hinzu), dann kommen neue Versionen mit deinen anderen Updates.

### Verbessert
- Linux: Das .deb nennt die Bibliotheken, die RustDo braucht, damit apt Fehlendes mitinstalliert.

### Behoben
- Android-Widget: Nach der Wahl einer Liste zeigt der Titel des Widgets ihren Namen (nicht „Mein Tag“), und ein Tipp darauf öffnet diese Liste in RustDo.

## 0.7.4 - 2026-12-23

### Behoben
- Windows: Kann RustDo die Grafikkarte nicht nutzen, versucht es jetzt wirklich als Nächstes OpenGL (vorher zweimal denselben Weg) und dann die Software-Darstellung von Windows, die in virtuellen Maschinen und über Remotedesktop ohne 3D-Grafik funktioniert.
- Windows: Mit RUSTDO_RENDERER auf gpu, opengl oder software (oder dem Start mit --software) wählst du, wie RustDo zeichnet. Das Protokoll nennt jetzt den verwendeten Weg, und die Meldung, wenn nichts geht, erklärt, was in einer virtuellen Maschine hilft.

## 0.7.3 - 2026-12-23

### Behoben
- Windows: RustDo startet wieder in virtuellen Maschinen, über Remotedesktop (zum Beispiel FreeRDP) und auf PCs ohne Grafiktreiber. Es weicht jetzt auf die Software-Darstellung von Windows aus, statt mit „no suitable adapter found“ abzubrechen, und wenn die Darstellung vom letzten Mal nicht mehr geht, versucht es die andere.

## 0.7.2 - 2026-12-23

### Verbessert
- Barrierefreiheit: Text, Links und Schaltflächen sind besser lesbar, mit einem Kontrast nach WCAG AA im hellen und im dunklen Design.
- Barrierefreiheit: Einstellungen › Darstellung › Textgröße macht alles größer, bis 200 %, auf allen Plattformen (auch Android).
- Barrierefreiheit: Screenreader unter Windows und Linux (Sprachausgabe, NVDA, Orca) hören jetzt Namen für Aufgaben, ihre Kästchen und Sterne, Unteraufgaben und Symbolschaltflächen wie ✖ Schließen statt Symbolen. Die Web-App kann jede Schaltfläche vorlesen, zu der du mit Tab wechselst (Einstellungen › Darstellung › Vorlesen).
- Website: eine Erklärung zur Barrierefreiheit (rustdo.app/accessibility.html, auch unter Einstellungen › Info), und die Seite lässt sich zoomen.

## 0.7.1 - 2026-12-23

### Verbessert
- Auch Unteraufgaben in einer Haushaltsliste können jemandem gegeben werden: Klicke in den Details auf das 👤 neben einer Unteraufgabe (oder klicke sie in der Liste mit rechts an › 👤 Wer). Abgehakte Unteraufgaben zeigen, wer sie erledigt hat, und zählen bei 🏆 der Woche mit, Meine zeigt auch Aufgaben mit einer Unteraufgabe von dir, und mit 🔄 Abwechseln geht jede Unteraufgabe an die nächste Person. Alle, die die Liste teilen, brauchen 0.7.1.

## 0.7.0 - 2026-12-22

### Neu
- Haushaltslisten: Klicke mit rechts auf eine Liste (oder halte sie gedrückt) und wähle Als Haushaltsliste nutzen. Jede Aufgabe kann jemandem gegeben werden (👤 Wer, in ihren Details), zeigt, wann und von wem sie zuletzt erledigt wurde, und Alle / Meine / ein Name oben zeigt, wessen Aufgaben du siehst.
- Abwechseln (🔄): Ist eine wiederkehrende Aufgabe erledigt, ist beim nächsten Mal die nächste Person dran, etwa beim Müll im Wochenwechsel.
- Ab Erledigung wiederholen: Eine wiederkehrende Aufgabe kann ab dem Tag zählen, an dem du sie erledigt hast, statt ab ihrem Fälligkeitsdatum (Freitag gesaugt, alle 3 Tage: am Montag wieder fällig).
- Eine Haushaltsliste zählt, wer diese Woche wie viel erledigt hat (🏆), und überfällige Aufgaben sind rot hervorgehoben.
- Einstellungen: Dein Name in Haushaltslisten. Alle, die eine Haushaltsliste teilen, brauchen RustDo 0.7.0 oder neuer, damit Namen und Wechsel nicht verloren gehen.

## 0.6.10 - 2026-12-20

### Verbessert
- Handys: In einer Liste ist Sortieren jetzt eine kleine ↕-Schaltfläche, sodass die 📌-Anheften-Schaltfläche daneben nicht mehr darunter verdeckt ist.
- Android: Vorbereitung für eine künftige Veröffentlichung bei Google Play. Für die App von GitHub ändert sich nichts, sie aktualisiert sich weiterhin selbst.

## 0.6.9 - 2026-12-16

### Neu
- Emojis sehen jetzt aus wie in deinen anderen Apps: farbig, mit den Emojis deines Geräts (von Windows oder Android), auch die neuesten, Flaggen, Hautfarben und Familien. Vorher hatte RustDo einen eigenen kleinen Satz in Schwarz-Weiß, sodass viele Emojis als leere Kästchen erschienen.
- Windows: 😀 neben „Aufgabe hinzufügen“ und 😀 Emoji… im Rechtsklick-Menü jedes Textfelds öffnen das Emoji-Feld von Windows (Win + . geht auch).
- Android: Tastaturen wie Gboard zeigen beim Tippen in RustDo jetzt ihre Emoji-Taste.

## 0.6.8 - 2026-12-12

### Neu
- Unteraufgaben lassen sich sortieren: am Griff ☰ ziehen, in der Liste oder im Detailbereich, oder rechtsklicken (auf dem Handy lange drücken) und Nach oben oder Nach unten wählen.
- Unteraufgaben direkt in der Liste bearbeiten: auf den Text klicken (oder tippen), ändern und mit Enter oder einem Klick daneben übernehmen; Esc macht es rückgängig. Abhaken geht jetzt über den Kreis, und das Rechtsklick-Menü hat auch Bearbeiten und Unteraufgabe löschen.

## 0.6.7 - 2026-12-06

### Neu
- Haftnotiz mit jemandem teilen: 👥 Teilen… im 🎨-Menü der Notiz gibt dir einen Code und einen Link. Die andere Person öffnet den Link (oder tritt mit dem Code einer geteilten Liste bei) und bekommt eine eigene Kopie; Änderungen an Text, Checkliste und Farben sehen dann beide. Ende-zu-Ende-verschlüsselt, wie geteilte Listen. Geteilte Notizen zeigen 👥 und haben einen eigenen Filter 👥 Geteilt, gruppiert auch eine eigene Überschrift.
- Haftnotizen: ✔ Aufgabe oder Liste im 🎨-Menü macht aus einer Notiz eine Aufgabe (eine Checkliste wird zu Unteraufgaben) oder eine Liste, benannt nach der ersten Zeile, mit einer Aufgabe für jede weitere Zeile oder jeden Checklisten-Eintrag. Als Aufgabe kopieren oder Als Liste kopieren macht dasselbe und behält die Notiz.
- Haftnotizen auf breiten Bildschirmen: ☰ Nach Abschnitt gruppieren (neben den Filtern) zeigt deine Notizen unter 📍 Angeheftet, jedem Abschnitt und Weitere Notizen, wie auf dem Handy. Schalte es aus, um deine eigene Anordnung zurückzubekommen. Die Filter erscheinen jetzt schon ab einem Abschnitt oder einer angehefteten Notiz, mit Weitere Notizen für Notizen ohne Abschnitt.

### Behoben
- Android: Die Tastatur zeigt jetzt Wortvorschläge, korrigiert automatisch und lässt dich in RustDos Textfeldern wischen. Vorher kam die Eingabe Taste für Taste bei RustDo an, sodass die Tastatur die Wörter nicht sehen konnte.

## 0.6.6 - 2026-12-06

### Behoben
- Android: In langen Haftnotizen lässt sich jetzt flüssig scrollen. Zieh den Text der Notiz, um zu scrollen (vorher wurde Text markiert und die Notiz sprang hin und her); tippe, um an der Stelle zu schreiben.
- Haftnotiz löschen: Löschen und Abbrechen erscheinen jetzt in der oberen Leiste der Notiz, genau dort, wo du auf 🗑 (oder das Menü) geklickt hast, statt auf der anderen Seite. Ein schneller Doppelklick auf 🗑 fragt nur nach und löscht nicht.

## 0.6.5 - 2026-12-05

### Neu
- Android: RustDo kann sich jetzt selbst aktualisieren (die APK von GitHub). Wenn eine neue Version erscheint, lädt es sie herunter und installiert sie, wenn du die App verlässt, damit sie beim nächsten Öffnen aktuell ist. Oder tippe im Hinweis auf Jetzt installieren.
- Beim ersten Mal fragt Android, ob RustDo Apps installieren darf, und einmal, ob du das Update bestätigst. Danach (ab Android 12) werden Updates ohne Nachfrage installiert. Ausschalten unter Einstellungen › Info › Updates automatisch installieren.
- Jeder Download wird mit der Prüfsumme verglichen, die GitHub veröffentlicht, und Android akzeptiert ihn nur, wenn er so signiert ist wie deine App. Die Version aus Google Play macht das nicht: Google Play aktualisiert sie.

## 0.6.4 - 2026-12-05

### Neu
- Haftnotizen durchsuchen: Die Seite „Haftnotizen“ hat ein Suchfeld (dort Strg+F). Es findet Notizen nach Text, Checklisten-Einträgen oder Bereich, zeigt nur diese (auf einer breiten Wand nebeneinander; deine Anordnung kommt zurück, wenn du die Suche leerst) und sucht auch im Archiv.
- Die Suche oben in der Seitenleiste findet jetzt auch Haftnotizen: Passende Notizen stehen unter den Aufgaben, mit der passenden Zeile. Ein Klick öffnet sie auf der Seite „Haftnotizen“.
- Angeheftete Listen: Zieh eine Aufgabe auf der Karte (an der Wand oder auf dem Desktop) nach oben oder unten, um die Liste neu zu ordnen. Die Liste wechselt zu „Meine Reihenfolge“, wie beim Ziehen in der Aufgabenliste.
- Notizen und angeheftete Listen auf dem Desktop können durchsichtig sein: ⚙ (oder 🎨) › Durchsichtig lässt den Desktop durch das Papier scheinen, der Text bleibt deckend.
- Rechtsklick (oder langes Drücken) auf jedes Textfeld: Ausschneiden, Kopieren, Einfügen und Alles auswählen.

## 0.6.3 - 2026-12-04

### Neu
- Beim Ausschalten lassen sich deine Daten jetzt auch vom Dienst löschen. Einstellungen › Meine Geräte synchronisieren › Ausschalten… hat ein Kästchen, um auch alles aus RustDo-Teilen (oder von deinem Hub) zu löschen. Liste teilen › Auf diesem Gerät nicht mehr synchronisieren… hat eines, um die Liste für alle darin zu löschen. Deine Aufgaben und Notizen bleiben immer auf deinem Gerät.
- Die Datenschutzerklärung ist unten in der Seitenleiste, unter Einstellungen › Info und in den Fenstern „Liste teilen“ und „Synchronisierung einschalten“ verlinkt, auf allen Plattformen.
- Die Web-Version zeigt ein kleines Feld „RustDo gibt es auch als App“ mit Downloads für Windows (Microsoft Store oder .exe), Android und Linux. Einmal geschlossen, kommt es nicht wieder.
- Eine Schaltfläche „Fehler oder Idee melden“ unter der Discord-Schaltfläche öffnet GitHub Issues, für Fehler und Wünsche.

### Verbessert
- Die Discord-Schaltfläche sagt jetzt einfach „Komm in den RustDo-Discord!“.
- Die Datenschutzerklärung erklärt jetzt deutlicher, was RustDo-Teilen speichert, wo, wie lange und wie du es löschst.

## 0.6.2 - 2026-12-04

### Neu
- QR-Codes: Der Code einer geteilten Liste und dein Sync-Schlüssel lassen sich als QR-Code zeigen (Liste teilen, oder Einstellungen › Meine Geräte synchronisieren › Sync-Schlüssel). Scanne ihn mit der Kamera eines Handys, und RustDo öffnet sich mit eingetragenem Code, ohne 24 Zeichen abzutippen.
- Neuer Code: Ist der Code oder Link einer geteilten Liste an die falsche Person gelangt, erstellt Liste teilen › Neuer Code einen neuen, und der alte funktioniert für niemanden mehr. Einstellungen › Meine Geräte synchronisieren › Neuer Sync-Schlüssel macht dasselbe für deinen Sync-Schlüssel, etwa wenn ein Gerät verloren ging.
- Android: RustDos Links (rustdo.app/join und rustdo.app/sync) öffnen sich in der App, wenn sie installiert ist, statt im Browser.

### Verbessert
- RustDo schaut alle 2 Minuten nach Änderungen von deinen anderen Geräten, solange sein Fenster im Hintergrund ist (alle 30 Sekunden, während du es nutzt), und sofort, wenn du zurückkommst. Deine eigenen Änderungen gehen weiter innerhalb von Sekunden raus.

## 0.6.1 - 2026-12-04

### Neu
- „Meine Geräte synchronisieren“ geht jetzt auch mit RustDo-Teilen: kein Hub nötig. Schalte die Synchronisierung in den Einstellungen ein und wähle RustDo-Teilen (die Voreinstellung). Deine Listen, Aufgaben, Haftnotizen, Einstellungen und Hintergrundbilder werden mit deinem Sync-Schlüssel Ende-zu-Ende-verschlüsselt, bevor sie das Gerät verlassen; RustDo kann sie nicht lesen.
- Du synchronisierst schon über deinen eigenen Hub? Einstellungen › Meine Geräte synchronisieren › Zu RustDo-Teilen umziehen gibt dir einen neuen, verschlüsselten Sync-Schlüssel für deine anderen Geräte. Oder nutze weiter deinen Hub: Er bleibt eine Wahl.
- Home Assistant: verbindet sich auch mit RustDo-Teilen (die Adresse ist vorausgefüllt), mit deinem 24-stelligen Sync-Schlüssel.

### Behoben
- Handys (Android und Web): Fenster mit langem Titel, etwa „So funktionieren Synchronisieren und Teilen“, ragten auf beiden Seiten über den Bildschirm hinaus.

### Verbessert
- „So funktionieren Synchronisieren und Teilen“ erklärt zuerst RustDo-Teilen und den eigenen Hub als Möglichkeit, alles zu Hause zu behalten.

## 0.6.0 - 2026-12-04

### Neu
- RustDo-Teilen: Teile eine Liste mit Familie und Freunden, ohne selbst etwas zu betreiben. Wähle „Liste teilen“ und schick den Code oder Link, den du bekommst; das funktioniert überall, nicht nur im heimischen WLAN. Es ist kostenlos.
- Geteilte Listen sind Ende-zu-Ende-verschlüsselt: Sie werden auf deinen Geräten verschlossen, bevor sie gesendet werden, und der Code ist der Schlüssel. RustDo-Teilen (und ein RustDo Hub ab 0.6) kann weder den Namen einer Liste noch ihre Aufgaben lesen.
- Tritt einer Liste bei, indem du ihren Code eingibst oder ihren Link einfügst. Ein Link öffnet die Web-App mit eingetragenem Code.
- Listen, die du schon über deinen eigenen Hub teilst, können zu RustDo-Teilen umziehen (Liste teilen › Zu RustDo-Teilen umziehen) oder bleiben, wo sie sind.
- Home Assistant: liest und ändert auch verschlüsselte geteilte Listen.

### Verbessert
- Dein eigener RustDo Hub bleibt: Wähle beim Teilen „Mein eigener RustDo Hub“. Bereits geteilte Listen behalten ihre Codes und synchronisieren wie immer, auch mit Leuten, die noch nicht aktualisiert haben. Wer ein älteres RustDo hat, kann einer neuen verschlüsselten Liste nicht beitreten: Bitte sie, zu aktualisieren.

## 0.5.8 - 2026-12-01

### Neu
- Verschiebe eine Aufgabe in eine andere Liste: Klicke sie mit der rechten Maustaste an (auf dem Handy: gedrückt halten) und wähle „In Liste verschieben“. Am Computer kannst du eine Aufgabe auch auf eine Liste in der Seitenleiste ziehen. Sie landet oben in dieser Liste, und „Rückgängig“ holt sie zurück.

## 0.5.7 - 2026-11-30

### Behoben
- Windows und Linux: Haftnotizen öffneten sich immer wieder von selbst auf dem Desktop, manchmal alle auf einmal, was den Computer verlangsamen konnte. Alle Notizen werden jetzt einmal vom Desktop genommen; ab jetzt erscheinen nur noch die, die du mit 🖥 dorthin legst.
- Nach dem Schließen von Notizfenstern konnte ein Klick auf 🖥 bei einer anderen Notiz alle geschlossenen wieder öffnen. RustDos Hauptfenster und sein Hintergrundhelfer führen ihre Änderungen jetzt zusammen, statt sie zu überschreiben.
- Nach einem Update wird ein noch laufender Hintergrundhelfer der alten Version neu gestartet, damit er Notizen nicht mehr auf die alte Art zeigt.

## 0.5.6 - 2026-11-29

### Neu
- Windows und Linux: Deine Haftnotizen hängen jetzt an einer Wand im RustDo-Fenster, wie in der Web-App, mit Einklappen, Bereichen und angehefteten Notizen. Um eine Notiz als eigenes Fenster auf dem Desktop zu behalten, klicke auf ihr 🖥; ein erneuter Klick (oder das Schließen des Fensters) nimmt sie wieder weg. Notizen landen nie von selbst auf dem Desktop: weder neue noch importierte noch solche von deinen anderen Geräten. Notizen, die schon auf deinem Desktop waren, bleiben dort, wo sie waren.
- Haftnotizen › Mehr › Alle vom Desktop nehmen schließt alle Notizfenster auf einmal.

### Behoben
- An der Wand brauchte das Löschen einer Notiz (oder ein anderer Knopf) manchmal einen zweiten Klick oder traf die Notiz daneben.
- Eine neue Notiz an der Wand konnte unter angehefteten Notizen landen. Die Notiz, die du gerade erstellt oder angeklickt hast, liegt jetzt immer oben.

## 0.5.5 - 2026-11-29

### Neu
- Android, Web und Linux: Import aus Microsoft Kurznotizen (Haftnotizen › Mehr). Kurznotizen speichert seine Notizen auf einem Windows-PC, deshalb erklärt eine kurze Anleitung die zwei Wege: in RustDo auf diesem PC importieren und „Meine Geräte synchronisieren“ bringt sie herüber, oder die Notizdatei (plum.sqlite) auf dieses Gerät kopieren und auswählen.
- Haftnotizen auch an der Wand einklappen (Web-App und die Wand im RustDo-Fenster): Der Pfeil links in der oberen Leiste einer Notiz oder ein Doppelklick auf die Leiste klappt sie auf ihre erste Zeile zusammen. Das gilt auch für angeheftete Listen.

### Behoben
- Nach einem Import an der Wand fordert dich die Meldung nicht mehr auf, Notizen anzuzeigen, die schon zu sehen sind.

## 0.5.4 - 2026-11-29

### Neu
- Windows und Linux: Wähle, wo Haftnotizen erscheinen (Einstellungen › Darstellung › Haftnotizen): auf dem Desktop, jede in einem eigenen Fenster, oder an einer Wand im RustDo-Fenster, wie in der Web-App.
- Klappe ein Haftnotiz- oder angeheftetes Listenfenster mit dem Pfeil links in der Titelleiste zusammen (oder doppelklicke auf die Titelleiste); der Pfeil klappt es wieder auf. Auf dem Handy und im Web tippst du auf eine Überschrift wie 📍 Angeheftet oder einen Bereich, um dessen Notizen einzuklappen.
- Der Import aus Microsoft Kurznotizen beginnt jetzt mit einer kurzen Anleitung: wie deine Notizen auf den PC kommen, ob Kurznotizen gefunden wurde, Import von einem anderen PC und was übernommen wird.

### Behoben
- Windows: Eine neue Haftnotiz aus dem RustDo-Fenster öffnete sich dahinter. Jetzt kommt sie nach vorn, bereit zum Tippen.
- Notizen von deinen anderen Geräten öffnen sich nicht mehr alle auf einmal als Fenster: Kommen viele zusammen (etwa ein Google-Notizen-Import auf dem Handy), bleiben sie verborgen und RustDo sagt dir, wie viele es sind. Schalte „Notizen von meinen anderen Geräten öffnen“ aus, damit alle verborgen bleiben.

## 0.5.3 - 2026-11-29

### Verbessert
- Handys und Tablets (Android-App und Web-App): Nach einem Wischen scrollt die Liste weiter und wird langsam ausgebremst, statt sofort stehen zu bleiben, wenn du den Finger hebst. Lange Listen und die Haftnotizen-Spalte sind so viel schneller durchgeblättert.

## 0.5.2 - 2026-11-28

### Neu
- Android: Auch hier kannst du deine Google-Notizen importieren (Haftnotizen › Mehr › Aus Google Notizen importieren). Wähle die Takeout-ZIP-Datei in der Dateiauswahl von Android; entpacken ist nicht nötig.
- Android: „Aus Sicherung wiederherstellen…“ wählt eine Sicherungsdatei mit der Dateiauswahl von Android (Einfügen geht weiterhin), und auch beim Import aus Microsoft To Do lässt sich eine Exportdatei wählen.

## 0.5.1 - 2026-11-28

### Neu
- Android: Einstellungen › Info › Diagnoseinfos kopieren, mit RustDos letztem Protokoll (auch von vor dem letzten Schließen), zum Mitschicken bei einer Fehlermeldung.

### Behoben
- Android: Einstellungen › Erinnerungen war leer. Dort gibt es jetzt „Benachrichtigungen für Erinnerungen“, und RustDo zeigt an, wenn Android keine Benachrichtigungen oder keine genauen Erinnerungszeiten erlaubt, mit einer Schaltfläche zum Erlauben.
- Android: Direkt nach dem Update auf 0.5.0 konnte RustDo auf dem Startbildschirm hängen bleiben, bis man es beendete. RustDo tut jetzt weniger beim Start: Es fragt nach der Erlaubnis für Benachrichtigungen, wenn du zum ersten Mal eine Erinnerung setzt (oder unter Einstellungen › Erinnerungen), und Widget und Erinnerungen werden im Hintergrund aktualisiert. Sollte es wieder passieren: RustDo beenden, öffnen und die Diagnoseinfos schicken (Einstellungen › Info).

## 0.5.0 - 2026-11-28

### Neu
- Angeheftete Listen: 📌 im Kopf einer Liste (oder Liste anheften per Rechtsklick) zeigt die Liste als Karte. Unter Windows und Linux ist das ein eigenes kleines Fenster auf dem Desktop, im Web und unter Android liegt sie an deiner Haftnotiz-Wand. Aufgaben direkt dort abhaken, markieren und hinzufügen.
- Haftnotizen: Bereiche (Einkaufen, Technik, …), Notizen oben anpinnen und nach Bereich filtern. Notizen können Checklisten sein, und du kannst eine Notiz in eine Aufgabe verwandeln oder eine Aufgabe in eine Notiz. Erledigte Notizen ins Archiv legen und später zurückholen.
- Deine Google-Notizen (Keep) aus einem Google-Takeout-Export importieren (Haftnotizen › Mehr › Aus Google Notizen importieren). Checklisten, Farben, angepinnte Notizen, Labels und archivierte Notizen kommen mit.
- Windows: die Notizen aus Microsoft Kurznotizen auf deinem PC importieren (Haftnotizen › Mehr).
- Wischen auf Handys und Tablets: eine Aufgabe nach rechts wischen erledigt sie, nach links löscht sie, und eine Haftnotiz wischen legt sie ins Archiv. Jedes Wischen lässt sich rückgängig machen.
- Die Einstellungen öffnen sich als Bereich neben deinen Aufgaben, mit Reitern: Darstellung, Erinnerungen, Synchronisieren & Teilen, Sicherungen und Info.
- Auch die Web-App kann Listen mit deiner Familie teilen (der Hub braucht dort eine https://-Adresse).
- Home Assistant: deine RustDo-Listen als To-do-Listen in Home Assistant, für Dashboards, Sprachsteuerung und Automationen. Installiere die RustDo-Integration mit HACS (siehe docs/home-assistant.md).
- Android: ein Widget für den Startbildschirm mit Mein Tag, Wichtig oder einer deiner Listen, um Aufgaben abzuhaken, ohne RustDo zu öffnen.
- Android: Erinnerungen kommen als Benachrichtigung, auch wenn RustDo geschlossen ist.

### Verbessert
- Android: Bilder wählst du mit der Fotoauswahl von Android, RustDo fragt also nicht mehr nach Zugriff auf deine Fotos.
- Android: für Android 16 gebaut und bereit für Google Play.

## 0.4.15 - 2026-11-28

### Neu
- Alle 2 Wochen wiederholen, oder in jedem anderen Abstand: alle 14 Tage, alle 3 Monate, alle 2 Jahre. Wähle unter Wiederholen „Alle 2 Wochen“, oder Täglich, Wöchentlich, Monatlich bzw. Jährlich und stelle die Zahl darunter bei „Alle [N]“ ein. Die Aufgabe zeigt „🔁 Alle 2 Wochen“.
- Der Import aus Microsoft To Do übernimmt diese Abstände (bisher wurde eine Aufgabe „alle 2 Wochen“ zu „wöchentlich“).
- Auf einem Gerät mit einer älteren RustDo-Version wiederholen sich diese Aufgaben im einfachen Abstand (wöchentlich, monatlich, …), bis es aktualisiert ist.

## 0.4.14 - 2026-11-28

### Behoben
- Android: In Dialogen wie „Synchronisierung einschalten“ ging die Tastatur weiterhin immer wieder auf und zu. Beim Öffnen der Tastatur wurde der Dialog zum Scrollen neu aufgebaut, wodurch das Feld die Auswahl verlor und die Tastatur sich wieder schloss. Dialoge rücken jetzt nur über die Tastatur, und das Feld bleibt ausgewählt. Dasselbe konnte bei „+ Neue Liste“ auf einem Tablet im Querformat passieren.

## 0.4.13 - 2026-11-28

### Behoben
- Android-App und Web-App auf Smartphones und Tablets: Beim Tippen in ein Feld weit unten auf dem Bildschirm („+ Neue Liste“, die Felder für Synchronisieren und Teilen) ging die Tastatur immer wieder auf und zu, und die Seite hüpfte. Die Tastatur verdeckte das Feld, wodurch sie sich schloss, wodurch das Feld wieder sichtbar wurde, wodurch sie sich wieder öffnete. Jetzt bleibt die Tastatur offen, solange ein Feld ausgewählt ist, und das Feld rückt über die Tastatur.
- Android: Die Seite folgt beim Einblenden der Tastatur keinen Messwerten mehr, die zwischen zwei Höhen flackern.

## 0.4.12 - 2026-11-28

### Behoben
- Android-Smartphones: Seit 0.4.11 waren Fenster wie „Neuigkeiten“ an den Bildschirmrand gequetscht und ohne Schließen-Schaltfläche, weil die Navigationsleiste für die Tastatur gehalten wurde. Sie sehen wieder aus wie vorher und rücken weiterhin über die Tastatur, wenn sie offen ist.

## 0.4.11 - 2026-11-28

### Behoben
- Tablets und Smartphones: Die Bildschirmtastatur konnte das Feld verdecken, in das du tippst (zum Beispiel beim Einschalten der Synchronisierung). Dialoge rücken jetzt in den Platz über der Tastatur und lassen sich dort scrollen, und die Web-App verkleinert sich über der Tastatur, statt dahinter zu verschwinden.
- Tablets im Querformat (Android-App und Web-App): Das Menü ließ sich nicht bis zu „Neue Liste“, Import, Haftnotizen und dem unteren Ende scrollen. Auf niedrigen Bildschirmen scrollt jetzt das ganze Menü.

## 0.4.10 - 2026-11-28

### Behoben
- Android: Kopieren erreichte die Zwischenablage des Telefons nicht, sodass ein kopierter Sync-Schlüssel, Freigabecode, eine Liste oder Sicherung nicht in anderen Apps eingefügt werden konnte. Jede Kopieren-Schaltfläche nutzt jetzt die Zwischenablage von Android und zeigt kurz „✔ Kopiert“.
- Die Felder für Hub-Adresse, Sync-Schlüssel und Freigabecode haben eine Schaltfläche 📋 Einfügen und „Einfügen“ per Rechtsklick (oder langem Drücken), unter Windows, Linux, Android und im Web, sodass ein anderswo kopierter Schlüssel direkt hineinkommt.

## 0.4.9 - 2026-11-28

### Verbessert
- Smartphones: Ziehe Haftnotizen am ☰-Griff in deine eigene Reihenfolge. Sie wird mit deinen anderen Smartphones abgeglichen (auf breiteren Bildschirmen platzierst du Notizen weiter frei auf der Pinnwand).
- Ziehst du eine Aufgabe oder Notiz an den oberen oder unteren Bildschirmrand, scrollt die Liste mit, sodass sie überallhin in einer langen Liste kann.
- Windows und Linux: Das RustDo-Symbol im Infobereich erscheint jetzt immer, wenn RustDo im Hintergrund läuft, auch wenn es nur für Erinnerungen da ist. Sein Menü hat „RustDo vollständig beenden“, das auch das Fenster schließt.
- Windows: Unter Einstellungen › Hintergrund gibt es „Auch erinnern, wenn RustDo geschlossen ist“. Schaltest du das und die Haftnotizen im Hintergrund aus, beendet das Schließen RustDo vollständig.
- Wenn du das Fenster zum ersten Mal schließt, während RustDo im Infobereich weiterläuft, sagt es dir das, mit einer Schaltfläche, um stattdessen vollständig zu beenden. Auch unter Einstellungen › Hintergrund gibt es „RustDo vollständig beenden“.
- Version aus dem Microsoft Store: Solange das Fenster geschlossen ist, installiert RustDo ein wartendes Store-Update selbst und startet danach wieder, statt das Update im Infobereich aufzuhalten.
- Der ☰-Griff zum Ziehen von Aufgaben erscheint auf Smartphones und Tablets jetzt bei jeder Sortierung; beim Verschieben wechselt die Liste von selbst zu „Meine Reihenfolge“.
- Nach dem Hinzufügen einer Aufgabe öffnet sich ihr Feld „Unteraufgabe hinzufügen“ direkt darunter (nicht oben in der Liste). Fügst du eine weitere Aufgabe hinzu, wandert das Feld dorthin; ✖ schließt es.

### Behoben
- Die Seite einer Liste zeigt jetzt dasselbe Symbol wie im Menü (🏠 für Aufgaben, 👥 für geteilte Listen, 📋 für eigene Listen, 📚 für Alle) statt ☰, das wie die Menü-Schaltfläche aussah.
- Smartphones und Tablets: Eine Aufgabe oben in der Liste am ☰-Griff nach unten zu ziehen, löste „Zum Aktualisieren ziehen“ aus, statt die Aufgabe zu verschieben.

## 0.4.8 - 2026-11-27

### Behoben
- Die Seite „Haftnotizen“ beginnt jetzt wie alle anderen Seiten: ☰ (auf Smartphones), der Titel, dann „+ Neue Notiz“ und ein Menü „Mehr“ (sichern, wiederherstellen, aufräumen), alles in einer Zeile.
- Smartphones und Tablets: Aufgaben lassen sich jetzt in die eigene Reihenfolge ziehen. In „Meine Reihenfolge“ hat jede Aufgabe einen ☰-Griff: Ziehe ihn nach oben oder unten (Ziehen an anderer Stelle scrollt weiterhin die Liste).
- Smartphones und Tablets: Auch Listen lassen sich jetzt neu anordnen, mit dem ☰-Griff an jeder Liste im Menü.
- Haftnotizen haben auf Smartphones und Tablets eine größere Ecke zum Ändern der Größe mit dem Finger.

## 0.4.7 - 2026-11-27

### Neu
- Aufgaben in eigener Reihenfolge: Ziehe eine Aufgabe nach oben oder unten (oder Rechtsklick bzw. langes Drücken › Nach oben, Nach unten, Ganz nach oben). Die Sortierung wechselt zu „Meine Reihenfolge“, die mit deinen anderen Geräten und geteilten Listen abgeglichen wird.
- Haftnotizen haben auf Smartphones und Tablets größere + / 🎨 / 🗑-Schaltflächen, die sich leicht antippen lassen.
- RustDo für Linux auf ARM64 (Raspberry-Pi-Desktops, ARM-Laptops): .deb, .rpm, AppImage und .tar.gz.
- RustDo Hub für Linux ohne Docker: fertige Downloads für PCs (x86_64) und Raspberry Pi (arm64) sowie ein Installationsskript, das den Hub als Dienst einrichtet, der mit dem Computer startet.
- RustDo für Linux gibt es jetzt auch als .rpm (Fedora, openSUSE) und als .tar.gz für jede Distribution, mit einem Installationsskript, das RustDo ins App-Menü aufnimmt.
- Schritt-für-Schritt-Einrichtung von RustDo Hub auf einem Synology-NAS (Container Manager), in der Hub-Anleitung und in RustDos „So funktionieren Synchronisieren und Teilen“.

### Behoben
- Web-App auf Android-Smartphones und -Tablets: Buchstaben konnten ungleichmäßig wirken, manche abgeschnitten oder verschoben (der Grafikchip zeichnete Text zu ungenau). Text wird jetzt mit voller Genauigkeit gezeichnet und ist so scharf wie in der Android-App.
- Android: Unter Einstellungen › Hintergrund fehlte die Schaltfläche „+ Bild…“, sodass keine eigenen Fotos möglich waren. Sie ist jetzt da und öffnet die Fotoauswahl von RustDo.
- Text ist über Hintergrundbildern besser lesbar: Datum, Hinweise und anderer heller Text verschwimmen nicht mehr mit dem Bild, im dunklen wie im hellen Design.

## 0.4.6 - 2026-11-27

### Neu
- Hintergrundbilder: Wähle unter Einstellungen › Hintergrund eines für die ganze App, und gib jeder Liste ihr eigenes (Rechtsklick oder langes Drücken auf die Liste › Hintergrund…). Wähle aus eingebauten Hintergründen oder deinen eigenen Bildern (unter Android zeigt RustDo deine Fotos, sobald du es erlaubst). „Hintergrund abdunkeln“ hält die Aufgaben gut lesbar.
- Hintergründe werden mit „Meine Geräte synchronisieren“ abgeglichen, auch deine eigenen Bilder: Ein am PC gewähltes Bild erscheint auch auf dem Smartphone. (Dafür braucht dein RustDo Hub Version 0.4.6 oder neuer.)
- Auch Haftnotizen können ein Bild haben: Öffne das 🎨-Menü einer Notiz › Bild und wähle ein eingebautes oder ein eigenes. Die Farbe der Notiz tönt es, damit der Text gut lesbar bleibt.
- „RustDo für deine anderen Geräte“ (im ⚙-Menü) zeigt alle Wege zu RustDo: Microsoft Store, Windows-Installer, Android, Linux, die Web-App und den Hub.
- Unten in den Listen eine Schaltfläche „Tritt der RustDo-Discord-Community bei!“ für Ideen, Fehler und Hilfe.
- RustDo Hub kann als Home-Assistant-App laufen: Füge im App-Store von Home Assistant das RustDo-Repository hinzu und installiere RustDo Hub. Mehr in der Hub-Anleitung.

### Behoben
- Web-App auf Smartphones und Tablets: Auf manchen Bildschirmen wirkten die Buchstaben gestaucht. „Scharfe Schrift“ (standardmäßig an, im ⚙-Menü) wirkt jetzt auch dort, wie in der Android-App.
- Das Docker-Image von RustDo Hub funktioniert jetzt auch, wenn sein Datenordner root gehört (häufig bei NAS-Geräten und in Home Assistant).

## 0.4.5 - 2026-11-26

### Behoben
- Android: Nachdem die Bildschirmtastatur ausgeblendet wurde (mit ihrer Ausblenden-Taste, der Zurück-Geste oder durch einen App-Wechsel), brachte ein Tippen auf ein Textfeld sie nicht zurück. Jetzt öffnet ein Tippen auf ein Feld immer die Tastatur, und sie kommt wieder, wenn du zu RustDo zurückkehrst.
- „Aufgabe hinzufügen“ zeigt eine Schaltfläche „Hinzufügen“, sobald du tippst, sodass eine Aufgabe auch ohne die Eingabetaste gespeichert werden kann.

## 0.4.4 - 2026-11-26

### Neu
- Liste anzeigen: eine große, gut lesbare Seite mit den Aufgaben einer Liste und ihren Notizen, zum Beispiel eine Medikamentenliste für den Arzt. Kopiere sie als Text für eine E-Mail oder Nachricht, oder drucke sie am Computer bzw. speichere sie als PDF. Du findest es neben dem Namen der Liste oder per Rechtsklick (langem Drücken) auf eine Liste.

### Verbessert
- Smartphones: Eine deutliche Zurück-Schaltfläche (ein Pfeil in einer runden Schaltfläche) ersetzt das kleine „<“ im Menü, in den Einstellungen, in den Aufgabendetails und bei den Haftnotizen.
- Android: Die Zurück-Taste und die Zurück-Geste funktionieren jetzt in RustDo. Zurück schließt, was offen ist, geht zur Liste und zu „Mein Tag“ zurück und verlässt von „Mein Tag“ aus die App.
- Listen neu anordnen: Ziehe eine Liste im Menü nach oben oder unten, oder halte sie auf dem Smartphone gedrückt und wähle „Nach oben“ oder „Nach unten“. Die neue Reihenfolge wird mit deinen anderen Geräten synchronisiert.
- Neue Installationen auf Deutsch, Spanisch oder Französisch starten mit dem 24-Stunden-Format, und der Name der Standardliste wechselt mit, wenn du die Sprache änderst.
- „Neuigkeiten“ erscheinen jetzt in deiner Sprache (Deutsch, Spanisch oder Französisch).
- RustDo Hub speichert jeden Tag eine Kopie seiner Daten (die letzten 14 Tage) in einem Ordner „backups“ neben hub.json.

## 0.4.3 - 2026-11-26

### Neu
- RustDo spricht jetzt auch Spanisch und Französisch: Unter Einstellungen › Sprache gibt es Español und Français neben English und Deutsch, und „Automatisch“ wählt sie, wenn dein Gerät sie nutzt. Daten erscheinen im jeweiligen Format, z. B. „Miércoles, 25 de noviembre“ und „Mercredi 25 novembre“.

## 0.4.2 - 2026-11-25

### Neu
- Direkt aus Microsoft To Do importieren: Wähle im Menü „Aus To Do importieren“ und dann „Mit Microsoft anmelden“. RustDo liest alle deine Listen, Aufgaben, Schritte, Notizen, Fälligkeitsdaten und Erinnerungen und zeigt, was importiert wird. Deine To Do-Daten werden nur gelesen, nie geändert. Funktioniert unter Windows, Linux, Android und in der Web-App, mit privaten sowie Geschäfts- oder Schulkonten von Microsoft.
- Auch Android kann jetzt aus Microsoft To Do importieren (per Anmeldung).

### Behoben
- Deutsch: Einige längere Meldungen, die noch auf Englisch erschienen, sind jetzt übersetzt.

## 0.4.1 - 2026-11-25

### Neu
- RustDo spricht Deutsch: Unter Einstellungen › Sprache gibt es Automatisch, English und Deutsch. „Automatisch“ folgt der Sprache deines Geräts. Daten erscheinen im deutschen Format, z. B. „Mittwoch, 25. November“.
- Die Sprachunterstützung ist jetzt eingebaut, sodass weitere Sprachen folgen können.

## 0.4.0 - 2026-11-25

### Neu
- Meine Geräte synchronisieren: Halte deine Listen, Aufgaben, Haftnotizen und Einstellungen (Design, Uhrzeitformat, Sortierung) auf all deinen Geräten gleich, auch in der Web-App, über deinen eigenen RustDo Hub. Schalte es in den Einstellungen unter „Meine Geräte synchronisieren“ ein: Dein erstes Gerät bekommt einen Sync-Schlüssel, deine anderen Geräte nutzen dieselbe Hub-Adresse und denselben Schlüssel. Jedes Gerät behält seine eigenen Erinnerungsfenster und die Position seiner Haftnotizen.
- Listen, die du mit der Familie teilst, bleiben von deiner eigenen Synchronisierung getrennt: Die anderen sehen nur die geteilte Liste, und deine anderen Geräte treten ihr von selbst bei.
- Für „Meine Geräte synchronisieren“ wird RustDo Hub 0.4.0 benötigt (aktualisiere das Docker-Image oder den Windows-Hub). Damit kann sich auch die Web-App verbinden, wenn der Hub eine https://-Adresse hat.
- Die Hub-Anleitung in den Einstellungen erklärt jetzt neben dem Teilen von Listen auch das Synchronisieren deiner eigenen Geräte.
