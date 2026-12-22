//! Strings for the native chrome — tray menu, update toasts, tray hint.
//!
//! The web app owns its own translations, but everything Rust draws sits
//! *outside* the webview and can't reach them. Those strings live here so the
//! desktop shell obeys the same rule as the rest of the platform: nothing
//! user-visible is hardcoded in one language.
//!
//! Every accessor matches every supported language. A new variant must
//! provide both the static labels and the formatted messages.

use sys_locale::get_locale;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ar,
    De,
    Es,
    Fr,
    PtBr,
    Sn,
}

impl Lang {
    /// Follows the OS display language. The webview picks its own locale from
    /// the user's account, but the tray is drawn before any page loads and
    /// before we know who is logging in — the OS is the only signal available
    /// that early, and it's the one every other native app uses too.
    fn detect() -> Self {
        Self::from_locale(get_locale().as_deref().unwrap_or_default())
    }

    fn from_locale(tag: &str) -> Self {
        let primary = tag.split(['-', '_', '.']).next().unwrap_or_default();
        match primary.to_ascii_lowercase().as_str() {
            "ar" => Self::Ar,
            "de" => Self::De,
            "es" => Self::Es,
            "fr" => Self::Fr,
            "pt" => Self::PtBr,
            "sn" | "sna" => Self::Sn,
            _ => Self::En,
        }
    }
}

/// Localized native-chrome strings, bound to the running app's product name.
#[derive(Clone, Debug)]
pub struct Strings {
    lang: Lang,
    product: String,
}

impl Strings {
    pub fn detect(product: String) -> Self {
        Self {
            lang: Lang::detect(),
            product,
        }
    }

    // ---- Tray menu ----------------------------------------------------

    pub fn tray_open(&self) -> String {
        match self.lang {
            Lang::En => format!("Open {}", self.product),
            Lang::Ar => format!("فتح {}", self.product),
            Lang::De => format!("{} öffnen", self.product),
            Lang::Es => format!("Abrir {}", self.product),
            Lang::Fr => format!("Ouvrir {}", self.product),
            Lang::PtBr => format!("Abrir {}", self.product),
            Lang::Sn => format!("Vhura {}", self.product),
        }
    }

    pub fn tray_check_updates(&self) -> String {
        match self.lang {
            Lang::En => "Check for Updates…",
            Lang::Ar => "البحث عن تحديثات…",
            Lang::De => "Nach Updates suchen…",
            Lang::Es => "Buscar actualizaciones…",
            Lang::Fr => "Rechercher des mises à jour…",
            Lang::PtBr => "Verificar atualizações…",
            Lang::Sn => "Tsvaga zvigadziriso…",
        }
        .to_owned()
    }

    pub fn tray_quit(&self) -> String {
        match self.lang {
            Lang::En => "Quit",
            Lang::Ar => "إنهاء",
            Lang::De => "Beenden",
            Lang::Es => "Salir",
            Lang::Fr => "Quitter",
            Lang::PtBr => "Sair",
            Lang::Sn => "Vhara app",
        }
        .to_owned()
    }

    // ---- Tray quick actions -------------------------------------------

    pub fn tray_pos(&self) -> String {
        match self.lang {
            Lang::En => "Point of Sale",
            Lang::Ar => "نقطة البيع",
            Lang::De => "Kasse",
            Lang::Es => "Punto de venta",
            Lang::Fr => "Caisse",
            Lang::PtBr => "Ponto de venda",
            Lang::Sn => "Panotengeswa",
        }
        .to_owned()
    }

    pub fn tray_work_inbox(&self) -> String {
        match self.lang {
            Lang::En => "Team inbox",
            Lang::Ar => "صندوق الفريق",
            Lang::De => "Team-Postfach",
            Lang::Es => "Bandeja del equipo",
            Lang::Fr => "Boîte de l’équipe",
            Lang::PtBr => "Caixa da equipe",
            Lang::Sn => "Bhokisi rechikwata",
        }
        .to_owned()
    }

    pub fn tray_dashboard(&self) -> String {
        match self.lang {
            Lang::En => "Dashboard",
            Lang::Ar => "لوحة التحكم",
            Lang::De => "Übersicht",
            Lang::Es => "Panel de control",
            Lang::Fr => "Tableau de bord",
            Lang::PtBr => "Painel",
            Lang::Sn => "Peji guru",
        }
        .to_owned()
    }

    pub fn tray_today(&self) -> String {
        match self.lang {
            Lang::En => "Today",
            Lang::Ar => "اليوم",
            Lang::De => "Heute",
            Lang::Es => "Hoy",
            Lang::Fr => "Aujourd’hui",
            Lang::PtBr => "Hoje",
            Lang::Sn => "Nhasi",
        }
        .to_owned()
    }

    // ---- Hide-to-tray hint (shown once, the first time X is pressed) ---

    pub fn tray_hint_title(&self) -> String {
        match self.lang {
            Lang::En => "Still running",
            Lang::Ar => "لا يزال قيد التشغيل",
            Lang::De => "Läuft im Hintergrund",
            Lang::Es => "Sigue en segundo plano",
            Lang::Fr => "Toujours en cours d’exécution",
            Lang::PtBr => "Em execução em segundo plano",
            Lang::Sn => "Ichiri kushanda",
        }
        .to_owned()
    }

    pub fn tray_hint_body(&self) -> String {
        match self.lang {
            Lang::En => format!(
                "{} is still running in the system tray so notifications keep arriving. Right-click the tray icon to quit.",
                self.product
            ),
            Lang::Ar => format!(
                "لا يزال {} يعمل في شريط النظام حتى تستمر الإشعارات في الوصول. انقر بزر الفأرة الأيمن على الأيقونة للإنهاء.",
                self.product
            ),
            Lang::De => format!("{} läuft im Hintergrund weiter, damit Sie Benachrichtigungen erhalten. Zum Beenden klicken Sie mit der rechten Maustaste auf das Symbol im Infobereich.", self.product),
            Lang::Es => format!("{} sigue en segundo plano para que recibas notificaciones. Para salir, haz clic con el botón derecho en el icono de la bandeja del sistema.", self.product),
            Lang::Fr => format!("{} continue de fonctionner en arrière-plan pour que vous receviez vos notifications. Pour quitter, faites un clic droit sur son icône dans la zone de notification.", self.product),
            Lang::PtBr => format!("O {} continua em execução para que você receba notificações. Para sair, clique com o botão direito no ícone da área de notificação.", self.product),
            Lang::Sn => format!("{} ichiri kushanda kuti murambe muchiwana zviziviso. Kuti muivhare, dzvanyai nebhatani rekurudyi pachiratidzo chayo munzvimbo yezviziviso.", self.product),
        }
    }

    // ---- Browser sign-in holding page ---------------------------------

    /// `rtl` drives both the document direction and the layout of the holding
    /// page, so Arabic doesn't render as mirrored-looking English.
    pub fn is_rtl(&self) -> bool {
        self.lang == Lang::Ar
    }

    pub fn html_lang(&self) -> &'static str {
        match self.lang {
            Lang::En => "en",
            Lang::Ar => "ar",
            Lang::De => "de",
            Lang::Es => "es",
            Lang::Fr => "fr",
            Lang::PtBr => "pt-BR",
            Lang::Sn => "sn",
        }
    }

    #[cfg(all(windows, not(legacy_win7)))]
    pub fn eta_sign_title(&self) -> String {
        match self.lang {
            Lang::En => "Sign Egyptian tax document",
            Lang::Ar => "توقيع مستند ضريبي مصري",
            Lang::De => "Ägyptisches Steuerdokument signieren",
            Lang::Es => "Firmar documento fiscal egipcio",
            Lang::Fr => "Signer un document fiscal égyptien",
            Lang::PtBr => "Assinar documento fiscal egípcio",
            Lang::Sn => "Sainai gwaro remutero reEgypt",
        }
        .to_owned()
    }

    #[cfg(all(windows, not(legacy_win7)))]
    pub fn eta_sign_body(
        &self,
        document: &str,
        issuer: &str,
        receiver: &str,
        amount: &str,
        production: bool,
    ) -> String {
        let environment = if production {
            match self.lang {
                Lang::En => "Production",
                Lang::Ar => "البيئة الفعلية",
                Lang::De => "Produktivumgebung",
                Lang::Es => "Producción",
                Lang::Fr => "Production",
                Lang::PtBr => "Produção",
                Lang::Sn => "Mamiriro ekushanda chaiwo",
            }
            .to_owned()
        } else {
            match self.lang {
                Lang::En => "Preproduction",
                Lang::Ar => "بيئة الاختبار",
                Lang::De => "Vorproduktion",
                Lang::Es => "Preproducción",
                Lang::Fr => "Préproduction",
                Lang::PtBr => "Pré-produção",
                Lang::Sn => "Mamiriro ekuedza",
            }
            .to_owned()
        };
        match self.lang {
            Lang::En => format!("Authorize your hardware token to sign {document} for {environment}?\n\nIssuer {issuer}\nReceiver {receiver}\nTotal {amount} EGP"),
            Lang::Ar => format!("هل تسمح لأداة التوقيع بتوقيع المستند {document} لبيئة «{environment}»؟\n\nالمُصدر {issuer}\nالمتلقي {receiver}\nالإجمالي {amount} جنيه مصري"),
            Lang::De => format!("Signatur mit Ihrem Hardware-Token für {document} in der Umgebung „{environment}“ erlauben?\n\nAussteller {issuer}\nEmpfänger {receiver}\nGesamtbetrag {amount} EGP"),
            Lang::Es => format!("¿Autorizas el uso de tu dispositivo de firma para firmar {document} en el entorno de {environment}?\n\nEmisor {issuer}\nDestinatario {receiver}\nTotal {amount} EGP"),
            Lang::Fr => format!("Autorisez-vous la signature de {document} avec votre clé physique dans l’environnement « {environment} » ?\n\nÉmetteur {issuer}\nDestinataire {receiver}\nTotal {amount} EGP"),
            Lang::PtBr => format!("Autoriza o uso do seu token físico para assinar {document} no ambiente de {environment}?\n\nEmissor {issuer}\nDestinatário {receiver}\nTotal {amount} EGP"),
            Lang::Sn => format!("Munobvumira kushandisa mudziyo wenyu wekusaina kuti musaine {document} munzvimbo iyi ({environment})?\n\nAbudisa {issuer}\nAnogamuchira {receiver}\nZvose {amount} EGP"),
        }
    }

    pub fn signin_welcome_title(&self) -> String {
        match self.lang {
            Lang::En => format!("Welcome to {}", self.product),
            Lang::Ar => format!("مرحباً بك في {}", self.product),
            Lang::De => format!("Willkommen bei {}", self.product),
            Lang::Es => format!("Te damos la bienvenida a {}", self.product),
            Lang::Fr => format!("Bienvenue sur {}", self.product),
            Lang::PtBr => format!("Boas-vindas ao {}", self.product),
            Lang::Sn => format!("Titambirei ku {}", self.product),
        }
    }

    pub fn signin_welcome_body(&self) -> String {
        match self.lang {
            Lang::En => "Sign in or create your account to get started. We'll open your browser so your password manager and Google sign-in work normally.",
            Lang::Ar => "سجّل الدخول أو أنشئ حسابك للبدء. سنفتح متصفحك ليعمل مدير كلمات المرور وتسجيل الدخول بجوجل كالمعتاد.",
            Lang::De => "Melden Sie sich an oder erstellen Sie ein Konto. Wir öffnen Ihren Browser, damit Sie Ihren Passwortmanager und die Google-Anmeldung wie gewohnt verwenden können.",
            Lang::Es => "Inicia sesión o crea una cuenta. Abriremos tu navegador para que puedas usar tu gestor de contraseñas o iniciar sesión con Google como siempre.",
            Lang::Fr => "Connectez-vous ou créez un compte. Votre navigateur s’ouvrira pour vous permettre d’utiliser votre gestionnaire de mots de passe ou de vous connecter avec Google comme d’habitude.",
            Lang::PtBr => "Entre ou crie uma conta. Vamos abrir seu navegador para você usar seu gerenciador de senhas ou entrar com o Google como de costume.",
            Lang::Sn => "Pindai kana kugadzira akaundi. Tichavhura bhurawuza renyu kuti mushandise chinochengeta mapasiwedhi kana kupinda neGoogle semazuva ose.",
        }.to_owned()
    }

    pub fn signin_cta(&self) -> String {
        match self.lang {
            Lang::En => "Log in or sign up",
            Lang::Ar => "تسجيل الدخول أو إنشاء حساب",
            Lang::De => "Anmelden oder registrieren",
            Lang::Es => "Iniciar sesión o registrarse",
            Lang::Fr => "Se connecter ou s’inscrire",
            Lang::PtBr => "Entrar ou criar conta",
            Lang::Sn => "Pindai kana kunyoresa",
        }
        .to_owned()
    }

    pub fn signin_title(&self) -> String {
        match self.lang {
            Lang::En => "Continue in your browser",
            Lang::Ar => "أكمِل من المتصفح",
            Lang::De => "Im Browser fortfahren",
            Lang::Es => "Continúa en tu navegador",
            Lang::Fr => "Continuez dans votre navigateur",
            Lang::PtBr => "Continue no navegador",
            Lang::Sn => "Endererai mubhurawuza",
        }
        .to_owned()
    }

    pub fn signin_body(&self) -> String {
        match self.lang {
            Lang::En => format!(
                "We opened {} sign-in in your browser. Finish signing in there and this window will pick up automatically.",
                self.product
            ),
            Lang::Ar => format!(
                "فتحنا صفحة تسجيل الدخول إلى {} في متصفحك. أكمِل تسجيل الدخول هناك وستتابع هذه النافذة تلقائيًا.",
                self.product
            ),
            Lang::De => format!("Die Anmeldung für {} ist im Browser geöffnet. Sobald Sie sich dort angemeldet haben, geht es hier automatisch weiter.", self.product),
            Lang::Es => format!("Hemos abierto la página de acceso a {} en tu navegador. Termina de iniciar sesión allí y esta ventana continuará automáticamente.", self.product),
            Lang::Fr => format!("La page de connexion à {} est ouverte dans votre navigateur. Une fois la connexion terminée, cette fenêtre prendra automatiquement le relais.", self.product),
            Lang::PtBr => format!("Abrimos a página de acesso ao {} no seu navegador. Assim que você entrar por lá, esta janela continuará automaticamente.", self.product),
            Lang::Sn => format!("Tavhura peji rekupinda mu {} mubhurawuza renyu. Pedzisai kupinda imomo. Hwindo rino richabva raenderera roga.", self.product),
        }
    }

    pub fn signin_retry(&self) -> String {
        match self.lang {
            Lang::En => "Open sign-in again",
            Lang::Ar => "افتح تسجيل الدخول مرة أخرى",
            Lang::De => "Anmeldung erneut öffnen",
            Lang::Es => "Volver a abrir el inicio de sesión",
            Lang::Fr => "Rouvrir la page de connexion",
            Lang::PtBr => "Reabrir página de acesso",
            Lang::Sn => "Vhurai peji rekupinda zvakare",
        }
        .to_owned()
    }

    // ---- Boot page (shown from the first frame, before any network) ----

    pub fn loading_title(&self) -> String {
        match self.lang {
            Lang::En => format!("Starting {}", self.product),
            Lang::Ar => format!("جارٍ تشغيل {}", self.product),
            Lang::De => format!("{} wird gestartet", self.product),
            Lang::Es => format!("Iniciando {}", self.product),
            Lang::Fr => format!("Démarrage de {}", self.product),
            Lang::PtBr => format!("Iniciando o {}", self.product),
            Lang::Sn => format!("Kuvhura {}", self.product),
        }
    }

    pub fn loading_body(&self) -> String {
        match self.lang {
            Lang::En => "One moment while we connect you.",
            Lang::Ar => "لحظة من فضلك، جارٍ الاتصال.",
            Lang::De => "Die Verbindung wird hergestellt. Bitte warten Sie kurz.",
            Lang::Es => "Un momento mientras te conectamos.",
            Lang::Fr => "Veuillez patienter pendant la connexion.",
            Lang::PtBr => "Aguarde enquanto estabelecemos a conexão.",
            Lang::Sn => "Mirirai zvishoma tichikubatanidzai.",
        }
        .to_owned()
    }

    // ---- Offline / unreachable backend --------------------------------

    pub fn offline_title(&self) -> String {
        match self.lang {
            Lang::En => format!("Can't reach {}", self.product),
            Lang::Ar => format!("تعذّر الوصول إلى {}", self.product),
            Lang::De => format!("{} ist nicht erreichbar", self.product),
            Lang::Es => format!("No se puede acceder a {}", self.product),
            Lang::Fr => format!("Impossible de joindre {}", self.product),
            Lang::PtBr => format!("Não foi possível acessar o {}", self.product),
            Lang::Sn => format!("Hatigoni kubatana ne {}", self.product),
        }
    }

    pub fn offline_body(&self) -> String {
        match self.lang {
            Lang::En => "Check your internet connection and try again. Everything you were working on is still here.",
            Lang::Ar => "تحقّق من اتصالك بالإنترنت وحاول مرة أخرى. كل ما كنت تعمل عليه لا يزال موجودًا.",
            Lang::De => "Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut. Ihre Arbeit ist noch da.",
            Lang::Es => "Revisa tu conexión a internet e inténtalo de nuevo. Tu trabajo sigue aquí.",
            Lang::Fr => "Vérifiez votre connexion Internet et réessayez. Votre travail est toujours là.",
            Lang::PtBr => "Confira sua conexão com a internet e tente de novo. Seu trabalho continua aqui.",
            Lang::Sn => "Tarirai kana muine indaneti, mozoedzazve. Basa renyu richiripo.",
        }.to_owned()
    }

    pub fn offline_retry(&self) -> String {
        match self.lang {
            Lang::En => "Try again",
            Lang::Ar => "إعادة المحاولة",
            Lang::De => "Erneut versuchen",
            Lang::Es => "Reintentar",
            Lang::Fr => "Réessayer",
            Lang::PtBr => "Tentar novamente",
            Lang::Sn => "Edzai zvakare",
        }
        .to_owned()
    }

    // ---- Incoming-call toast buttons ----------------------------------

    /// Toast-button copy; the Windows 7 build draws no toasts (kept so both builds share one i18n table).
    #[cfg_attr(legacy_win7, allow(dead_code))]
    pub fn call_answer(&self) -> String {
        match self.lang {
            Lang::En => "Answer",
            Lang::Ar => "الرد",
            Lang::De => "Annehmen",
            Lang::Es => "Contestar",
            Lang::Fr => "Répondre",
            Lang::PtBr => "Atender",
            Lang::Sn => "Dairai",
        }
        .to_owned()
    }

    /// Toast-button copy; the Windows 7 build draws no toasts (kept so both builds share one i18n table).
    #[cfg_attr(legacy_win7, allow(dead_code))]
    pub fn call_decline(&self) -> String {
        match self.lang {
            Lang::En => "Decline",
            Lang::Ar => "رفض",
            Lang::De => "Ablehnen",
            Lang::Es => "Rechazar",
            Lang::Fr => "Refuser",
            Lang::PtBr => "Recusar",
            Lang::Sn => "Rambai",
        }
        .to_owned()
    }

    // ---- Downloads ----------------------------------------------------

    pub fn download_done_title(&self) -> String {
        match self.lang {
            Lang::En => "Download complete",
            Lang::Ar => "اكتمل التنزيل",
            Lang::De => "Download abgeschlossen",
            Lang::Es => "Descarga completada",
            Lang::Fr => "Téléchargement terminé",
            Lang::PtBr => "Download concluído",
            Lang::Sn => "Dhaunirodhi yapera",
        }
        .to_owned()
    }

    /// Toast-button copy; the Windows 7 build draws no toasts (kept so both builds share one i18n table).
    #[cfg_attr(legacy_win7, allow(dead_code))]
    pub fn download_reveal(&self) -> String {
        match self.lang {
            Lang::En => "Show in folder",
            Lang::Ar => "إظهار في المجلد",
            Lang::De => "Im Ordner anzeigen",
            Lang::Es => "Mostrar en la carpeta",
            Lang::Fr => "Afficher dans le dossier",
            Lang::PtBr => "Mostrar na pasta",
            Lang::Sn => "Ratidzai muforodha",
        }
        .to_owned()
    }

    pub fn download_failed_title(&self) -> String {
        match self.lang {
            Lang::En => "Download failed",
            Lang::Ar => "فشل التنزيل",
            Lang::De => "Download fehlgeschlagen",
            Lang::Es => "Error de descarga",
            Lang::Fr => "Échec du téléchargement",
            Lang::PtBr => "Falha no download",
            Lang::Sn => "Dhaunirodhi yakundikana",
        }
        .to_owned()
    }

    // ---- Tray: start with the system ----------------------------------

    /// Named the way each platform names it in its own settings, so the item
    /// reads like something the OS offers rather than something we invented.
    pub fn tray_autostart(&self) -> String {
        match self.lang {
            Lang::En => if cfg!(target_os = "macos") {
                "Open at Login"
            } else if cfg!(windows) {
                "Start with Windows"
            } else {
                "Start on login"
            }
            .to_string(),
            Lang::Ar => "التشغيل عند بدء النظام".to_string(),
            Lang::De => "Bei der Anmeldung starten".to_owned(),
            Lang::Es => "Abrir al iniciar sesión".to_owned(),
            Lang::Fr => "Ouvrir à la connexion".to_owned(),
            Lang::PtBr => "Abrir ao iniciar a sessão".to_owned(),
            Lang::Sn => "Vhura pandinopinda".to_owned(),
        }
    }

    // ---- First-run autostart offer -------------------------------------

    pub fn autostart_prompt_title(&self) -> String {
        match self.lang {
            Lang::En => "Start with your computer?",
            Lang::Ar => "التشغيل مع بدء تشغيل جهازك؟",
            Lang::De => "Beim Hochfahren starten?",
            Lang::Es => "¿Abrir al encender el equipo?",
            Lang::Fr => "Ouvrir au démarrage de l’ordinateur ?",
            Lang::PtBr => "Abrir ao ligar o computador?",
            Lang::Sn => "Ivhurwe panotanga kombiyuta here?",
        }
        .to_owned()
    }

    pub fn autostart_prompt_body(&self) -> String {
        match self.lang {
            Lang::En => format!(
                "Let {} start when you sign in — tucked away in the tray — so bookings, messages and calls reach you all day. You can change this anytime from the tray icon.",
                self.product
            ),
            Lang::Ar => format!(
                "اسمح لـ {} بالبدء عند تسجيل دخولك — في شريط النظام — لتصلك الحجوزات والرسائل والمكالمات طوال اليوم. يمكنك تغيير ذلك في أي وقت من أيقونة شريط النظام.",
                self.product
            ),
            Lang::De => format!("Lassen Sie {} bei der Anmeldung im Hintergrund starten, um Buchungen, Nachrichten und Anrufe zu empfangen. Sie können das jederzeit über das Symbol im Infobereich ändern.", self.product),
            Lang::Es => format!("Abre {} en segundo plano al iniciar sesión para recibir reservas, mensajes y llamadas todo el día. Puedes cambiar esta opción desde el icono de la bandeja del sistema.", self.product),
            Lang::Fr => format!("Lancez {} en arrière-plan à la connexion pour recevoir réservations, messages et appels toute la journée. Vous pouvez modifier ce choix depuis l’icône de la zone de notification.", self.product),
            Lang::PtBr => format!("Inicie o {} em segundo plano ao entrar no computador para receber agendamentos, mensagens e chamadas o dia todo. Mude essa opção quando quiser pelo ícone na área de notificação.", self.product),
            Lang::Sn => format!("Bvumirai {} kuvhurika yoga pamunopinda kuti mugamuchire mabhukingi, mameseji nenhare zuva rose. Munogona kuchinja izvi pachiratidzo chayo munzvimbo yezviziviso.", self.product),
        }
    }

    pub fn autostart_prompt_not_now(&self) -> String {
        match self.lang {
            Lang::En => "Not now",
            Lang::Ar => "ليس الآن",
            Lang::De => "Jetzt nicht",
            Lang::Es => "Ahora no",
            Lang::Fr => "Pas maintenant",
            Lang::PtBr => "Agora não",
            Lang::Sn => "Kwete izvozvi",
        }
        .to_owned()
    }

    // ---- Updater ------------------------------------------------------

    // ---- Update prompt (asks before installing) -----------------------

    pub fn update_prompt_title(&self) -> String {
        match self.lang {
            Lang::En => format!("A new version of {} is available", self.product),
            Lang::Ar => format!("يتوفر إصدار جديد من {}", self.product),
            Lang::De => format!("Eine neue Version von {} ist verfügbar", self.product),
            Lang::Es => format!("Hay una nueva versión de {}", self.product),
            Lang::Fr => format!("Une nouvelle version de {} est disponible", self.product),
            Lang::PtBr => format!("Há uma nova versão do {}", self.product),
            Lang::Sn => format!("Pane vhezheni itsva ye {}", self.product),
        }
    }

    /// Shows both versions so the user can see exactly what changes.
    pub fn update_prompt_body(&self, current: &str, next: &str) -> String {
        match self.lang {
            Lang::En => format!(
                "{current} → {next}\n\nWould you like to install it now? {} will restart and take you back to where you left off.",
                self.product
            ),
            Lang::Ar => format!(
                "{current} ← {next}\n\nهل تريد تثبيته الآن؟ سيُعاد تشغيل {} وسيعيدك إلى حيث توقفت.",
                self.product
            ),
            Lang::De => format!("{current} → {next}\n\nJetzt installieren? {} startet neu und bringt Sie an die letzte Stelle zurück.", self.product),
            Lang::Es => format!("{current} → {next}\n\n¿Quieres instalarla ahora? {} se reiniciará y volverás al punto donde te quedaste.", self.product),
            Lang::Fr => format!("{current} → {next}\n\nVoulez-vous l’installer maintenant ? {} redémarrera et vous pourrez reprendre là où vous en étiez.", self.product),
            Lang::PtBr => format!("{current} → {next}\n\nQuer instalar agora? O {} vai reiniciar e você voltará ao ponto em que parou.", self.product),
            Lang::Sn => format!("{current} → {next}\n\nMunoda kuiisa izvozvi here? {} ichavhurikazve mokwanisa kuenderera pamakagumira.", self.product),
        }
    }

    pub fn update_install_now(&self) -> String {
        match self.lang {
            Lang::En => "Install now",
            Lang::Ar => "التثبيت الآن",
            Lang::De => "Jetzt installieren",
            Lang::Es => "Instalar ahora",
            Lang::Fr => "Installer maintenant",
            Lang::PtBr => "Instalar agora",
            Lang::Sn => "Isai izvozvi",
        }
        .to_owned()
    }

    pub fn update_remind_later(&self) -> String {
        match self.lang {
            Lang::En => "Remind me later",
            Lang::Ar => "ذكّرني لاحقاً",
            Lang::De => "Später erinnern",
            Lang::Es => "Recordármelo más tarde",
            Lang::Fr => "Me le rappeler plus tard",
            Lang::PtBr => "Lembrar mais tarde",
            Lang::Sn => "Ndiyeuchidzei gare gare",
        }
        .to_owned()
    }

    pub fn update_skip_version(&self) -> String {
        match self.lang {
            Lang::En => "Skip this version",
            Lang::Ar => "تخطّي هذا الإصدار",
            Lang::De => "Diese Version überspringen",
            Lang::Es => "Omitir esta versión",
            Lang::Fr => "Ignorer cette version",
            Lang::PtBr => "Pular esta versão",
            Lang::Sn => "Svetukai vhezheni iyi",
        }
        .to_owned()
    }

    pub fn update_notes_heading(&self) -> String {
        match self.lang {
            Lang::En => "What's new",
            Lang::Ar => "ما الجديد",
            Lang::De => "Neuigkeiten",
            Lang::Es => "Novedades",
            Lang::Fr => "Nouveautés",
            Lang::PtBr => "Novidades",
            Lang::Sn => "Zvitsva",
        }
        .to_owned()
    }

    /// Shown when the release manifest carries no notes. Saying nothing at all
    /// would leave a labelled but empty panel, which reads as broken.
    pub fn update_notes_fallback(&self) -> String {
        match self.lang {
            Lang::En => "Improvements and fixes across the app.",
            Lang::Ar => "تحسينات وإصلاحات في مختلف أنحاء التطبيق.",
            Lang::De => "Verbesserungen und Fehlerbehebungen in der gesamten App.",
            Lang::Es => "Mejoras y correcciones en toda la aplicación.",
            Lang::Fr => "Améliorations et corrections dans toute l’application.",
            Lang::PtBr => "Melhorias e correções em todo o aplicativo.",
            Lang::Sn => "Kuvandudza nekugadzirisa zvikanganiso muapp.",
        }
        .to_owned()
    }

    pub fn update_progress_downloading(&self) -> String {
        match self.lang {
            Lang::En => "Downloading the update…",
            Lang::Ar => "جارٍ تنزيل التحديث…",
            Lang::De => "Update wird heruntergeladen…",
            Lang::Es => "Descargando la actualización…",
            Lang::Fr => "Téléchargement de la mise à jour…",
            Lang::PtBr => "Baixando a atualização…",
            Lang::Sn => "Kudhaunirodha chigadziriso…",
        }
        .to_owned()
    }

    pub fn update_progress_installing(&self) -> String {
        match self.lang {
            Lang::En => format!("Installing. {} will restart in a moment.", self.product),
            Lang::Ar => format!("جارٍ التثبيت. سيُعاد تشغيل {} بعد لحظات.", self.product),
            Lang::De => format!("Installation läuft. {} startet gleich neu.", self.product),
            Lang::Es => format!("Instalando. {} se reiniciará en un momento.", self.product),
            Lang::Fr => format!(
                "Installation en cours. {} va redémarrer dans un instant.",
                self.product
            ),
            Lang::PtBr => format!("Instalando. O {} vai reiniciar em instantes.", self.product),
            Lang::Sn => format!(
                "Chigadziriso chiri kuiswa. {} ichavhurikazve munguva pfupi.",
                self.product
            ),
        }
    }

    pub fn update_download_failed(&self) -> String {
        match self.lang {
            Lang::En => "The update couldn't be downloaded. Check your internet connection and try again.",
            Lang::Ar => "تعذّر تنزيل التحديث. تحقّق من اتصالك بالإنترنت وحاول مرة أخرى.",
            Lang::De => "Das Update konnte nicht heruntergeladen werden. Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut.",
            Lang::Es => "No se pudo descargar la actualización. Revisa tu conexión a internet e inténtalo de nuevo.",
            Lang::Fr => "Impossible de télécharger la mise à jour. Vérifiez votre connexion Internet et réessayez.",
            Lang::PtBr => "Não foi possível baixar a atualização. Confira sua conexão com a internet e tente de novo.",
            Lang::Sn => "Tatadza kudhaunirodha chigadziriso. Tarirai kana muine indaneti, mozoedzazve.",
        }.to_owned()
    }

    pub fn update_downloading_title(&self) -> String {
        match self.lang {
            Lang::En => "Update available",
            Lang::Ar => "يتوفر تحديث",
            Lang::De => "Update verfügbar",
            Lang::Es => "Actualización disponible",
            Lang::Fr => "Mise à jour disponible",
            Lang::PtBr => "Atualização disponível",
            Lang::Sn => "Pane chigadziriso",
        }
        .to_owned()
    }

    pub fn update_downloading_body(&self) -> String {
        match self.lang {
            Lang::En => format!("Downloading the latest version of {}…", self.product),
            Lang::Ar => format!("جارٍ تنزيل أحدث إصدار من {}…", self.product),
            Lang::De => format!(
                "Die neueste Version von {} wird heruntergeladen…",
                self.product
            ),
            Lang::Es => format!("Descargando la última versión de {}…", self.product),
            Lang::Fr => format!("Téléchargement de la dernière version de {}…", self.product),
            Lang::PtBr => format!("Baixando a versão mais recente do {}…", self.product),
            Lang::Sn => format!("Kudhaunirodha vhezheni itsva ye {}…", self.product),
        }
    }

    pub fn update_installing_title(&self) -> String {
        match self.lang {
            Lang::En => "Finishing update",
            Lang::Ar => "جارٍ إكمال التحديث",
            Lang::De => "Update wird abgeschlossen",
            Lang::Es => "Finalizando la actualización",
            Lang::Fr => "Fin de la mise à jour",
            Lang::PtBr => "Concluindo a atualização",
            Lang::Sn => "Kupedzisa kuisa chigadziriso",
        }
        .to_owned()
    }

    pub fn update_installing_body(&self) -> String {
        match self.lang {
            Lang::En => format!("{} will restart to finish installing.", self.product),
            Lang::Ar => format!("سيُعاد تشغيل {} لإكمال التثبيت.", self.product),
            Lang::De => format!(
                "{} startet neu, um die Installation abzuschließen.",
                self.product
            ),
            Lang::Es => format!(
                "{} se reiniciará para completar la instalación.",
                self.product
            ),
            Lang::Fr => format!(
                "{} va redémarrer pour terminer l’installation.",
                self.product
            ),
            Lang::PtBr => format!(
                "O {} vai reiniciar para concluir a instalação.",
                self.product
            ),
            Lang::Sn => format!(
                "{} ichavhurikazve kuti ipedze kuisa chigadziriso.",
                self.product
            ),
        }
    }

    pub fn update_none_title(&self) -> String {
        match self.lang {
            Lang::En => "You're up to date",
            Lang::Ar => "أنت على أحدث إصدار",
            Lang::De => "Sie sind auf dem neuesten Stand",
            Lang::Es => "Todo al día",
            Lang::Fr => "Tout est à jour",
            Lang::PtBr => "Tudo atualizado",
            Lang::Sn => "Hapana chitsva chinodiwa",
        }
        .to_owned()
    }

    pub fn update_none_body(&self) -> String {
        match self.lang {
            Lang::En => format!("{} is running the latest version.", self.product),
            Lang::Ar => format!("يعمل {} على أحدث إصدار.", self.product),
            Lang::De => format!("Sie verwenden die neueste Version von {}.", self.product),
            Lang::Es => format!("Ya tienes la última versión de {}.", self.product),
            Lang::Fr => format!("Vous utilisez la dernière version de {}.", self.product),
            Lang::PtBr => format!(
                "Você está usando a versão mais recente do {}.",
                self.product
            ),
            Lang::Sn => format!("Muri kushandisa vhezheni yazvino ye {}.", self.product),
        }
    }

    pub fn update_failed_title(&self) -> String {
        match self.lang {
            Lang::En => "Couldn't check for updates",
            Lang::Ar => "تعذّر البحث عن تحديثات",
            Lang::De => "Suche nach Updates fehlgeschlagen",
            Lang::Es => "No se pudieron buscar actualizaciones",
            Lang::Fr => "Impossible de vérifier les mises à jour",
            Lang::PtBr => "Não foi possível verificar se há atualizações",
            Lang::Sn => "Tatadza kutsvaga zvigadziriso",
        }
        .to_owned()
    }

    pub fn update_failed_body(&self) -> String {
        match self.lang {
            Lang::En => "Check your internet connection and try again.",
            Lang::Ar => "تحقّق من اتصالك بالإنترنت وحاول مرة أخرى.",
            Lang::De => "Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut.",
            Lang::Es => "Revisa tu conexión a internet e inténtalo de nuevo.",
            Lang::Fr => "Vérifiez votre connexion Internet et réessayez.",
            Lang::PtBr => "Confira sua conexão com a internet e tente de novo.",
            Lang::Sn => "Tarirai kana muine indaneti, mozoedzazve.",
        }
        .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_shell_follows_os_language_and_keeps_version_and_product() {
        for (tag, expected) in [
            ("en-GB", "en"),
            ("ar-EG", "ar"),
            ("DE_de", "de"),
            ("es-MX", "es"),
            ("fr-CA", "fr"),
            ("pt_BR.UTF-8", "pt-BR"),
            ("sn-ZW", "sn"),
            ("sna", "sn"),
            ("unknown", "en"),
        ] {
            let strings = Strings {
                lang: Lang::from_locale(tag),
                product: "ORCAA".into(),
            };
            assert_eq!(strings.html_lang(), expected);
            assert_eq!(strings.is_rtl(), expected == "ar");
            for text in [
                strings.tray_open(),
                strings.signin_body(),
                strings.update_prompt_body("1.2", "1.3"),
            ] {
                assert!(text.contains("ORCAA"));
            }
            let update = strings.update_prompt_body("1.2", "1.3");
            assert!(update.contains("1.2") && update.contains("1.3"));
            if expected != "en" {
                assert_ne!(strings.tray_quit(), "Quit");
                assert_ne!(strings.offline_retry(), "Try again");
            }
        }
    }
}
