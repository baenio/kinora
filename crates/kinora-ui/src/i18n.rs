//! A small, dependency-free translation layer for the interface chrome.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    English,
    German,
    Spanish,
    French,
}

impl Language {
    pub const ALL: [Language; 4] = [
        Language::English,
        Language::German,
        Language::Spanish,
        Language::French,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::German => "de",
            Self::Spanish => "es",
            Self::French => "fr",
        }
    }

    /// The language's own name, always written in that language.
    pub fn native_label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::French => "Français",
        }
    }

    pub fn from_code(code: &str) -> Self {
        let code = code.trim().to_ascii_lowercase();
        match code.get(..2).unwrap_or(&code) {
            "de" => Self::German,
            "es" => Self::Spanish,
            "fr" => Self::French,
            _ => Self::English,
        }
    }
}

/// Translate `key` for `lang`, falling back to English.
pub fn tr(lang: Language, key: &str) -> &'static str {
    let table: &[(&str, [&str; 4])] = TABLES;
    for (name, values) in table {
        if *name == key {
            return values[lang as usize];
        }
    }
    ""
}

/// Table layout: key, then English, German, Spanish, French.
static TABLES: &[(&str, [&str; 4])] = &[
    ("app.name", ["Kinora", "Kinora", "Kinora", "Kinora"]),
    // Navigation
    ("nav.home", ["Home", "Start", "Inicio", "Accueil"]),
    ("nav.people", ["People", "Personen", "Personas", "Personnes"]),
    ("nav.charts", ["Charts", "Diagramme", "Gráficos", "Graphiques"]),
    (
        "nav.timeline",
        ["Timeline", "Zeitleiste", "Cronología", "Chronologie"],
    ),
    ("nav.places", ["Places", "Orte", "Lugares", "Lieux"]),
    ("nav.sources", ["Sources", "Quellen", "Fuentes", "Sources"]),
    ("nav.media", ["Media", "Medien", "Medios", "Médias"]),
    (
        "nav.research",
        ["Research", "Forschung", "Investigación", "Recherche"],
    ),
    ("nav.reports", ["Reports", "Berichte", "Informes", "Rapports"]),
    (
        "nav.statistics",
        ["Statistics", "Statistik", "Estadísticas", "Statistiques"],
    ),
    (
        "nav.settings",
        ["Settings", "Einstellungen", "Ajustes", "Réglages"],
    ),
    ("nav.projects", ["Family trees", "Stammbäume", "Árboles", "Arbres"]),
    // Header
    ("header.file", ["File", "Datei", "Archivo", "Fichier"]),
    ("header.view", ["View", "Ansicht", "Vista", "Affichage"]),
    ("header.saved", ["Saved", "Gespeichert", "Guardado", "Enregistré"]),
    (
        "header.unsaved",
        ["Unsaved", "Nicht gespeichert", "Sin guardar", "Non enregistré"],
    ),
    ("header.search", ["Search", "Suchen", "Buscar", "Rechercher"]),
    // Status bar
    (
        "status.saved",
        [
            "All changes saved",
            "Alle Änderungen gespeichert",
            "Todos los cambios guardados",
            "Toutes les modifications sont enregistrées",
        ],
    ),
    ("status.local", ["Local files", "Lokale Dateien", "Archivos locales", "Fichiers locaux"]),
    (
        "status.web",
        ["Browser build", "Browser-Version", "Versión web", "Version navigateur"],
    ),
    ("status.people", ["people", "Personen", "personas", "personnes"]),
    ("status.families", ["families", "Familien", "familias", "familles"]),
    ("status.sources", ["sources", "Quellen", "fuentes", "sources"]),
    (
        "status.untitled",
        ["No file selected", "Keine Datei gewählt", "Sin archivo", "Aucun fichier"],
    ),
    // Welcome / library
    ("welcome.title", ["Your family trees", "Ihre Stammbäume", "Sus árboles familiares", "Vos arbres généalogiques"]),
    (
        "welcome.subtitle",
        [
            "Everything stays on this device. Choose a tree to continue, or start a new one.",
            "Alles bleibt auf diesem Gerät. Wählen Sie einen Stammbaum oder beginnen Sie einen neuen.",
            "Todo permanece en este dispositivo. Elija un árbol o cree uno nuevo.",
            "Tout reste sur cet appareil. Choisissez un arbre ou créez-en un nouveau.",
        ],
    ),
    ("welcome.new", ["New family tree", "Neuer Stammbaum", "Nuevo árbol familiar", "Nouvel arbre généalogique"]),
    ("welcome.new_empty", ["Start empty", "Leer beginnen", "Empezar vacío", "Partir de zéro"]),
    (
        "welcome.new_sample",
        ["Start with a sample tree", "Mit Beispielbaum beginnen", "Empezar con un árbol de ejemplo", "Partir d'un arbre d'exemple"],
    ),
    ("welcome.open_file", ["Open a file", "Datei öffnen", "Abrir un archivo", "Ouvrir un fichier"]),
    ("welcome.import", ["Import GEDCOM", "GEDCOM importieren", "Importar GEDCOM", "Importer un GEDCOM"]),
    ("welcome.empty_title", ["Start your first family tree", "Beginnen Sie Ihren ersten Stammbaum", "Cree su primer árbol familiar", "Créez votre premier arbre"]),
    (
        "welcome.empty_body",
        [
            "A quiet place for names, dates, photographs and the stories that hold them together. Nothing leaves this device.",
            "Ein ruhiger Ort für Namen, Daten, Fotos und die Geschichten dazwischen. Nichts verlässt dieses Gerät.",
            "Un lugar tranquilo para nombres, fechas, fotos y las historias que los unen. Nada sale de este dispositivo.",
            "Un endroit paisible pour les noms, les dates, les photos et les histoires qui les relient. Rien ne quitte cet appareil.",
        ],
    ),
    ("welcome.rename", ["Rename", "Umbenennen", "Cambiar nombre", "Renommer"]),
    ("welcome.delete", ["Delete", "Löschen", "Eliminar", "Supprimer"]),
    ("welcome.open", ["Open", "Öffnen", "Abrir", "Ouvrir"]),
    ("welcome.people", ["people", "Personen", "personas", "personnes"]),
    ("welcome.updated", ["Updated", "Aktualisiert", "Actualizado", "Mis à jour"]),
    ("welcome.delete_title", ["Delete this family tree?", "Diesen Stammbaum löschen?", "¿Eliminar este árbol familiar?", "Supprimer cet arbre ?"]),
    (
        "welcome.delete_body",
        [
            "The tree is removed from Kinora. Files you exported are not affected.",
            "Der Stammbaum wird aus Kinora entfernt. Exportierte Dateien bleiben erhalten.",
            "El árbol se quitará de Kinora. Los archivos exportados no se modifican.",
            "L'arbre sera retiré de Kinora. Les fichiers exportés ne sont pas modifiés.",
        ],
    ),
    ("welcome.cancel", ["Cancel", "Abbrechen", "Cancelar", "Annuler"]),
    ("welcome.name", ["Family tree name", "Name des Stammbaums", "Nombre del árbol", "Nom de l'arbre"]),
    ("welcome.create", ["Create", "Erstellen", "Crear", "Créer"]),
    ("welcome.language", ["Language", "Sprache", "Idioma", "Langue"]),
    ("welcome.back", ["All family trees", "Alle Stammbäume", "Todos los árboles", "Tous les arbres"]),
    ("welcome.close", ["Close family tree", "Stammbaum schließen", "Cerrar árbol", "Fermer l'arbre"]),
    (
        "welcome.recent_hint",
        [
            "Tip: every tree is a single file you can copy, back up or carry to another computer.",
            "Tipp: Jeder Stammbaum ist eine einzelne Datei, die Sie kopieren oder sichern können.",
            "Consejo: cada árbol es un único archivo que puede copiar o guardar.",
            "Astuce : chaque arbre est un fichier unique que vous pouvez copier ou sauvegarder.",
        ],
    ),
    // Inspector
    ("inspector.title", ["Inspector", "Inspektor", "Inspector", "Inspecteur"]),
    ("inspector.open", ["Open profile", "Profil öffnen", "Abrir perfil", "Ouvrir le profil"]),
    ("inspector.edit", ["Edit", "Bearbeiten", "Editar", "Modifier"]),
    ("inspector.add_relative", ["Add relative", "Angehörige hinzufügen", "Añadir familiar", "Ajouter un proche"]),
    ("inspector.set_home", ["Set as home", "Als Stammbaum-Person", "Fijar como principal", "Définir comme racine"]),
    ("inspector.recent", ["Recent events", "Letzte Ereignisse", "Eventos recientes", "Événements récents"]),
    ("inspector.vitals", ["Vitals", "Lebensdaten", "Datos vitales", "Données vitales"]),
    ("inspector.parents", ["Parents", "Eltern", "Padres", "Parents"]),
    ("inspector.partners", ["Partners", "Partner", "Parejas", "Conjoints"]),
    ("inspector.children", ["Children", "Kinder", "Hijos", "Enfants"]),
    ("inspector.born", ["Born", "Geboren", "Nacimiento", "Naissance"]),
    ("inspector.died", ["Died", "Gestorben", "Fallecimiento", "Décès"]),
    ("inspector.age", ["Age", "Alter", "Edad", "Âge"]),
    ("inspector.sex", ["Sex", "Geschlecht", "Sexo", "Sexe"]),
    ("inspector.tags", ["Tags", "Tags", "Etiquetas", "Étiquettes"]),
    ("home.open_home", ["Open home person", "Stammbaum-Person öffnen", "Abrir persona principal", "Ouvrir la personne racine"]),
    ("home.view_pedigree", ["View pedigree", "Ahnentafel ansehen", "Ver genealogía", "Voir la généalogie"]),
    ("home.add_person", ["Add person", "Person hinzufügen", "Añadir persona", "Ajouter une personne"]),
    ("common.person", ["Person", "Person", "Persona", "Personne"]),
    ("sidebar.new_person", ["New person", "Neue Person", "Nueva persona", "Nouvelle personne"]),
    ("common.add", ["Add", "Hinzufügen", "Añadir", "Ajouter"]),
    // Home
    ("home.your_family", ["Your family", "Ihre Familie", "Su familia", "Votre famille"]),
    ("home.home_person", ["Home person", "Stammbaum-Person", "Persona principal", "Personne racine"]),
    ("home.glance", ["At a glance", "Auf einen Blick", "De un vistazo", "En un coup d'œil"]),
    ("home.recent", ["Recently edited", "Zuletzt bearbeitet", "Editado recientemente", "Modifié récemment"]),
    ("home.research", ["Research queue", "Forschungsliste", "Preguntas abiertas", "Questions en cours"]),
    ("home.on_this_day", ["On this day", "An diesem Tag", "En este día", "Ce jour-là"]),
    ("home.open", ["Open", "Öffnen", "Abrir", "Ouvrir"]),
    ("home.statistics", ["Statistics", "Statistik", "Estadísticas", "Statistiques"]),
    ("home.all_people", ["All people", "Alle Personen", "Todas las personas", "Toutes les personnes"]),
    ("home.people", ["People", "Personen", "Personas", "Personnes"]),
    ("home.generations", ["Generations", "Generationen", "Generaciones", "Générations"]),
    ("home.places", ["Places", "Orte", "Lugares", "Lieux"]),
    ("home.sources", ["Sources", "Quellen", "Fuentes", "Sources"]),
    ("home.completeness", ["Completeness", "Vollständigkeit", "Completitud", "Complétude"]),
    ("home.living", ["living", "lebend", "vivos", "vivants"]),
    ("home.depth", ["recorded depth", "erfasste Tiefe", "profundidad", "profondeur"]),
    ("home.countries", ["countries", "Länder", "países", "pays"]),
    ("home.cited", ["people cited", "Personen belegt", "personas citadas", "personnes citées"]),
    (
        "home.fields",
        ["birth, death, source", "Geburt, Tod, Quelle", "nacimiento, muerte, fuente", "naissance, décès, source"],
    ),
    // Settings
    ("settings.appearance", ["Appearance", "Darstellung", "Apariencia", "Apparence"]),
    ("settings.type", ["Type", "Schrift", "Tipografía", "Typographie"]),
    ("settings.window", ["Window", "Fenster", "Ventana", "Fenêtre"]),
    ("settings.motion", ["Motion", "Bewegung", "Movimiento", "Mouvement"]),
    ("settings.saving", ["Saving", "Speichern", "Guardado", "Enregistrement"]),
    ("settings.privacy", ["Privacy", "Privatsphäre", "Privacidad", "Confidentialité"]),
    ("settings.about", ["About", "Über", "Acerca de", "À propos"]),
    ("settings.project_details", ["Project details", "Projektdetails", "Detalles del proyecto", "Détails du projet"]),
    ("settings.accent", ["Accent colour", "Akzentfarbe", "Color de acento", "Couleur d'accent"]),
    ("settings.reset", ["Reset", "Zurücksetzen", "Restablecer", "Réinitialiser"]),
    ("settings.corners", ["Corners", "Ecken", "Esquinas", "Coins"]),
    ("settings.ui_font", ["Interface font", "Schrift der Oberfläche", "Fuente de la interfaz", "Police de l'interface"]),
    ("settings.display_font", ["Heading font", "Überschriftenschrift", "Fuente de títulos", "Police des titres"]),
    ("settings.birth_years", ["Birth years in charts", "Geburtsjahre in Diagrammen", "Años en los gráficos", "Années dans les graphiques"]),
    ("settings.sidebar", ["Sidebar open", "Seitenleiste geöffnet", "Barra lateral abierta", "Barre latérale ouverte"]),
    ("settings.inspector", ["Inspector open", "Inspektor geöffnet", "Inspector abierto", "Inspecteur ouvert"]),
    ("settings.controls_left", ["Window buttons on the left", "Fensterknöpfe links", "Botones a la izquierda", "Boutons à gauche"]),
    ("settings.animations", ["Animations", "Animationen", "Animaciones", "Animations"]),
    ("settings.speed", ["Animation speed", "Animationsgeschwindigkeit", "Velocidad", "Vitesse"]),
    ("settings.autosave", ["Autosave", "Automatisch speichern", "Guardado automático", "Enregistrement auto"]),
    ("settings.interval", ["Interval", "Intervall", "Intervalo", "Intervalle"]),
    ("settings.autosave_note", ["Autosave is always on. Choose when changes are written.", "Automatisches Speichern ist immer aktiv. Wählen Sie, wann Änderungen geschrieben werden.", "El guardado automático siempre está activo. Elija cuándo se guardan los cambios.", "L'enregistrement automatique est toujours actif. Choisissez quand écrire les modifications."]),
    ("settings.privacy_note", ["Softens living people in reports and hides private notes.", "Schwächt lebende Personen in Berichten ab und verbirgt private Notizen.", "Suaviza a las personas vivas en los informes y oculta notas privadas.", "Atténue les personnes vivantes dans les rapports et masque les notes privées."]),
    ("settings.theme", ["Theme", "Design", "Tema", "Thème"]),
    ("settings.palette", ["Palette", "Palette", "Paleta", "Palette"]),
    ("settings.density", ["Density", "Dichte", "Densidad", "Densité"]),
    ("settings.text_size", ["Text size", "Textgröße", "Tamaño del texto", "Taille du texte"]),
    ("settings.charts", ["Charts", "Diagramme", "Gráficos", "Graphiques"]),
    ("settings.project", ["Project", "Projekt", "Proyecto", "Projet"]),
    ("settings.language", ["Language", "Sprache", "Idioma", "Langue"]),
    (
        "settings.language_hint",
        [
            "Applies to menus, the project library and the main views.",
            "Gilt für Menüs, die Stammbaumübersicht und die Hauptansichten.",
            "Se aplica a los menús, la biblioteca y las vistas principales.",
            "S'applique aux menus, à la bibliothèque et aux vues principales.",
        ],
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_a_translation() {
        for (key, values) in TABLES {
            for (index, value) in values.iter().enumerate() {
                assert!(
                    !value.is_empty(),
                    "missing translation for {key} in language {index}"
                );
            }
        }
    }

    #[test]
    fn language_codes_round_trip() {
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), language);
        }
        assert_eq!(Language::from_code("de-DE"), Language::German);
    }
}
