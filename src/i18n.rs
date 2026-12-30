use crate::models::{Lang, PortfolioData};

#[derive(Clone, Copy)]
pub struct UiCopy {
    pub title_suffix: &'static str,
    pub skip_link: &'static str,
    pub nav_primary_aria: &'static str,
    pub nav_mobile_aria: &'static str,
    pub lang_aria: &'static str,
    pub menu: &'static str,
    pub close: &'static str,
    pub open_menu_aria: &'static str,
    pub close_menu_aria: &'static str,
    pub nav_work: &'static str,
    pub nav_capabilities: &'static str,
    pub nav_notes: &'static str,
    pub nav_about: &'static str,
    pub nav_contact: &'static str,
    pub cta_projects: &'static str,
    pub cta_contact: &'static str,
    pub meta_stack: &'static str,
    pub meta_hosting: &'static str,
    pub label_location: &'static str,
    pub label_availability: &'static str,
    pub profile_photo_caption: &'static str,
    pub profile_photo_hint: &'static str,
    pub profile_placeholder_aria: &'static str,
    pub avatar_alt: &'static str,
    pub placeholder_badge: &'static str,
    pub placeholder_note: &'static str,
    pub projects_title: &'static str,
    pub projects_lead: &'static str,
    pub projects_loading_title: &'static str,
    pub projects_loading_desc: &'static str,
    pub projects_error_title: &'static str,
    pub retry: &'static str,
    pub filter_aria: &'static str,
    pub filter_all: &'static str,
    pub search_label: &'static str,
    pub search_placeholder: &'static str,
    pub count_fmt_prefix: &'static str,
    pub count_fmt_mid: &'static str,
    pub count_fmt_suffix: &'static str,
    pub empty_data_title: &'static str,
    pub empty_data_desc: &'static str,
    pub reload_data: &'static str,
    pub empty_filter_title: &'static str,
    pub empty_filter_desc: &'static str,
    pub reset_filters: &'static str,
    pub stack_aria: &'static str,
    pub tech_filter_prefix: &'static str,
    pub read_summary: &'static str,
    pub view_details: &'static str,
    pub cap_title: &'static str,
    pub cap_lead: &'static str,
    pub cap_loading_title: &'static str,
    pub cap_loading_desc: &'static str,
    pub cap_error_title: &'static str,
    pub cap_error_desc: &'static str,
    pub cap_empty_title: &'static str,
    pub cap_empty_desc: &'static str,
    pub cap_tags_aria: &'static str,
    pub notes_title: &'static str,
    pub notes_lead: &'static str,
    pub read_note: &'static str,
    pub about_title: &'static str,
    pub about_loading_title: &'static str,
    pub about_loading_desc: &'static str,
    pub about_error_title: &'static str,
    pub about_error_desc: &'static str,
    pub cv_fallback: &'static str,
    pub experience_title: &'static str,
    pub experience_empty_title: &'static str,
    pub experience_empty_desc: &'static str,
    pub contact_title: &'static str,
    pub contact_lead: &'static str,
    pub copy_email: &'static str,
    pub email_copied: &'static str,
    pub email_not_active: &'static str,
    pub not_set: &'static str,
    pub err_summary_prefix: &'static str,
    pub err_summary_suffix: &'static str,
    pub label_name: &'static str,
    pub placeholder_name: &'static str,
    pub err_name: &'static str,
    pub placeholder_email: &'static str,
    pub err_email: &'static str,
    pub label_subject: &'static str,
    pub placeholder_subject: &'static str,
    pub err_subject: &'static str,
    pub label_message: &'static str,
    pub placeholder_message: &'static str,
    pub err_message: &'static str,
    pub submit_draft: &'static str,
    pub clear_form: &'static str,
    pub draft_heading: &'static str,
    pub draft_note: &'static str,
    pub draft_subj_label: &'static str,
    pub draft_from_label: &'static str,
    pub copy_draft: &'static str,
    pub draft_copied: &'static str,
    pub open_mail_app: &'static str,
    pub dialog_close_project_aria: &'static str,
    pub dialog_close_note_aria: &'static str,
    pub dialog_role: &'static str,
    pub dialog_problem: &'static str,
    pub dialog_approach: &'static str,
    pub dialog_outcome: &'static str,
    pub dialog_open_repo: &'static str,
    pub dialog_open_releases: &'static str,
    pub dialog_open_demo: &'static str,
    pub dialog_open_full_image: &'static str,
    pub kernel_image_alt: &'static str,
    pub kernel_video_alt: &'static str,
    pub webui_image_alt: &'static str,
    pub dialog_no_links: &'static str,
    pub dialog_read_article: &'static str,
    pub dialog_no_article_link: &'static str,
    pub dialog_copy_link: &'static str,
    pub dialog_link_copied: &'static str,
    pub active_label: &'static str,
    pub video_pause: &'static str,
    pub video_play: &'static str,
    pub video_pause_aria: &'static str,
    pub video_play_aria: &'static str,
}

pub fn copy(lang: Lang) -> &'static UiCopy {
    match lang {
        Lang::Id => &COPY_ID,
        Lang::En => &COPY_EN,
        Lang::Ja => &COPY_JA,
        Lang::Zh => &COPY_ZH,
        Lang::Ko => &COPY_KO,
        Lang::Ru => &COPY_RU,
        Lang::Es => &COPY_ES,
        Lang::Pt => &COPY_PT,
        Lang::De => &COPY_DE,
        Lang::Fr => &COPY_FR,
    }
}

pub fn format_count(lang: Lang, shown: usize, total: usize) -> String {
    let c = copy(lang);
    format!(
        "{}{}{}{}{}",
        c.count_fmt_prefix, shown, c.count_fmt_mid, total, c.count_fmt_suffix
    )
}

pub fn format_error_summary(lang: Lang, count: usize) -> String {
    match lang {
        Lang::En => {
            if count == 1 {
                "Please fix 1 field before creating the draft.".to_string()
            } else {
                format!("Please fix {} fields before creating the draft.", count)
            }
        }
        Lang::Es => {
            if count == 1 {
                "Corrige 1 campo antes de generar el borrador.".to_string()
            } else {
                format!("Corrige {} campos antes de generar el borrador.", count)
            }
        }
        Lang::Pt => {
            if count == 1 {
                "Corrija 1 campo antes de gerar o rascunho.".to_string()
            } else {
                format!("Corrija {} campos antes de gerar o rascunho.", count)
            }
        }
        Lang::De => {
            if count == 1 {
                "Bitte korrigieren Sie 1 Feld.".to_string()
            } else {
                format!("Bitte korrigieren Sie {} Felder.", count)
            }
        }
        Lang::Fr => {
            if count == 1 {
                "Veuillez corriger 1 champ avant de créer le brouillon.".to_string()
            } else {
                format!("Veuillez corriger {} champs avant de créer le brouillon.", count)
            }
        }
        Lang::Ru => format!("Полей к исправлению: {}.", count),
        _ => {
            let c = copy(lang);
            format!("{}{}{}", c.err_summary_prefix, count, c.err_summary_suffix)
        }
    }
}

const COPY_ID: UiCopy = UiCopy {
    title_suffix: "Developer Custom Kernel POCO X3 Pro",
    skip_link: "Lewati ke konten utama",
    nav_primary_aria: "Navigasi utama",
    nav_mobile_aria: "Navigasi seluler",
    lang_aria: "Pilih bahasa",
    menu: "Menu",
    close: "Tutup",
    open_menu_aria: "Buka menu navigasi",
    close_menu_aria: "Tutup menu navigasi",
    nav_work: "Karya",
    nav_capabilities: "Kemampuan",
    nav_notes: "Catatan",
    nav_about: "Tentang",
    nav_contact: "Kontak",
    cta_projects: "Lihat daftar proyek",
    cta_contact: "Kirim pesan",
    meta_stack: "Stack situs: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "Target hosting: Vercel CDN",
    label_location: "Lokasi",
    label_availability: "Status",
    profile_photo_caption: "[FOTO PROFIL]",
    profile_photo_hint: "Isi avatar_url di public/projects.json",
    profile_placeholder_aria: "Placeholder foto profil",
    avatar_alt: "Foto profil Dalu Raziq Hidayatullah berdiri di samping mobil sedan biru",
    placeholder_badge: "Contoh sementara",
    placeholder_note: " Sebagian data di halaman ini masih bersifat sementara.",
    projects_title: "Daftar Proyek",
    projects_lead: "Pilih kategori, ketik kata kunci, atau klik tag teknologi untuk menyaring proyek. Buka salah satu proyek untuk membaca konteks dan tautan repositorinya.",
    projects_loading_title: "Memuat daftar proyek",
    projects_loading_desc: "Mengambil data terbaru dari /projects.json.",
    projects_error_title: "Gagal memuat data proyek",
    retry: "Coba muat ulang",
    filter_aria: "Filter kategori proyek",
    filter_all: "Semua",
    search_label: "Cari proyek atau teknologi",
    search_placeholder: "Contoh: KernelSU, WebUI, C",
    count_fmt_prefix: "Menampilkan ",
    count_fmt_mid: " dari ",
    count_fmt_suffix: " proyek",
    empty_data_title: "Belum ada proyek di berkas data",
    empty_data_desc: "Tambahkan minimal satu proyek pada array projects di public/projects.json.",
    reload_data: "Muat ulang data",
    empty_filter_title: "Tidak ada proyek yang cocok",
    empty_filter_desc: "Filter atau kata kunci saat ini tidak menemukan proyek. Reset filter untuk melihat semua daftar.",
    reset_filters: "Reset filter",
    stack_aria: "Teknologi proyek",
    tech_filter_prefix: "Saring proyek dengan ",
    read_summary: "Baca ringkasan",
    view_details: "Lihat detail",
    cap_title: "Fokus Kemampuan",
    cap_lead: "Ringkasan bidang yang rutin saya kerjakan. Klik salah satu tag teknologi untuk langsung menyaring proyek terkait.",
    cap_loading_title: "Memuat daftar kemampuan",
    cap_loading_desc: "Mengambil data dari /projects.json.",
    cap_error_title: "Daftar kemampuan belum tersedia",
    cap_error_desc: "Bagian ini muncul otomatis setelah /projects.json berhasil dimuat.",
    cap_empty_title: "Belum ada daftar kemampuan",
    cap_empty_desc: "Tambahkan entri pada array capabilities di public/projects.json.",
    cap_tags_aria: "Teknologi terkait",
    notes_title: "Catatan Teknis",
    notes_lead: "Catatan kerja seputar build dan pengujian custom kernel POCO X3 Pro serta perancangan WebUI kontrol berbasis KernelSU.",
    read_note: "Baca catatan",
    about_title: "Tentang & Riwayat",
    about_loading_title: "Memuat profil",
    about_loading_desc: "Mengambil biografi dan riwayat dari /projects.json.",
    about_error_title: "Profil belum tersedia",
    about_error_desc: "Muat ulang /projects.json untuk menampilkan biografi dan riwayat.",
    cv_fallback: "Unduh CV (PDF)",
    experience_title: "Riwayat",
    experience_empty_title: "Belum ada riwayat",
    experience_empty_desc: "Tambahkan entri pada array experience di public/projects.json.",
    contact_title: "Kontak",
    contact_lead: "Silakan siapkan draf pesan lewat formulir ini. Anda bisa menyalin draf atau membukanya langsung di aplikasi email ke daluraziq2@gmail.com.",
    copy_email: "Salin email",
    email_copied: "Alamat email disalin.",
    email_not_active: "Belum aktif",
    not_set: "[Belum diisi]",
    err_summary_prefix: "Ada ",
    err_summary_suffix: " kolom yang perlu diperbaiki sebelum draf bisa dibuat.",
    label_name: "Nama",
    placeholder_name: "Nama Anda",
    err_name: "Masukkan nama minimal 2 karakter.",
    placeholder_email: "email@example.com",
    err_email: "Masukkan alamat email yang valid (contoh: nama@domain.com).",
    label_subject: "Subjek",
    placeholder_subject: "Topik diskusi atau kolaborasi",
    err_subject: "Masukkan subjek minimal 3 karakter.",
    label_message: "Pesan",
    placeholder_message: "Tulis detail pertanyaan atau topik yang ingin dibahas...",
    err_message: "Tuliskan isi pesan minimal 10 karakter.",
    submit_draft: "Siapkan draf pesan",
    clear_form: "Kosongkan",
    draft_heading: "Draf siap dikirim",
    draft_note: "Formulir ini tidak mengirim email otomatis dari server. Salin draf di bawah atau buka di aplikasi email.",
    draft_subj_label: "Subjek",
    draft_from_label: "Dari",
    copy_draft: "Salin draf pesan",
    draft_copied: "Draf pesan disalin.",
    open_mail_app: "Buka di aplikasi email",
    dialog_close_project_aria: "Tutup detail proyek",
    dialog_close_note_aria: "Tutup catatan teknis",
    dialog_role: "Peran",
    dialog_problem: "Masalah",
    dialog_approach: "Pendekatan",
    dialog_outcome: "Status & hasil",
    dialog_open_repo: "Buka repositori ↗",
    dialog_open_releases: "Rilis ↗",
    dialog_open_demo: "Buka demo ↗",
    dialog_open_full_image: "Lihat ukuran penuh ↗",
    kernel_image_alt: "Tampilan BakaSU pada POCO X3 Pro dengan kernel 4.19.404-g30426637, Android 16, SuSFS v2.4.0, dan SELinux Enforcing",
    kernel_video_alt: "Banner animasi E404 Kernel untuk POCO X3 Pro (vayu)",
    webui_image_alt: "Tampilan panel WebUI E404 Kernel R8 pada POCO X3 Pro (vayu) dengan tombol aksi serta pantauan CPU dan GPU",
    dialog_no_links: "Tautan repositori dan demo belum diisi.",
    dialog_read_article: "Baca selengkapnya ↗",
    dialog_no_article_link: "Tautan artikel eksternal belum diisi.",
    dialog_copy_link: "Salin tautan",
    dialog_link_copied: "Tautan disalin.",
    active_label: "Aktif",
    video_pause: "Jeda",
    video_play: "Putar",
    video_pause_aria: "Jeda video banner",
    video_play_aria: "Putar video banner",
};

const COPY_EN: UiCopy = UiCopy {
    title_suffix: "POCO X3 Pro Custom Kernel Developer",
    skip_link: "Skip to main content",
    nav_primary_aria: "Primary navigation",
    nav_mobile_aria: "Mobile navigation",
    lang_aria: "Choose language",
    menu: "Menu",
    close: "Close",
    open_menu_aria: "Open navigation menu",
    close_menu_aria: "Close navigation menu",
    nav_work: "Projects",
    nav_capabilities: "Skills",
    nav_notes: "Notes",
    nav_about: "About",
    nav_contact: "Contact",
    cta_projects: "View projects",
    cta_contact: "Get in touch",
    meta_stack: "Built with: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "Hosting: Vercel CDN",
    label_location: "Location",
    label_availability: "Status",
    profile_photo_caption: "[PROFILE PHOTO]",
    profile_photo_hint: "Set avatar_url in public/projects.json",
    profile_placeholder_aria: "Profile photo placeholder",
    avatar_alt: "Profile photo of Dalu Raziq Hidayatullah standing next to a blue sedan",
    placeholder_badge: "Draft data",
    placeholder_note: " Some entries on this page are still draft values.",
    projects_title: "Projects",
    projects_lead: "Filter by category, search by keyword, or click a technology tag. Open any entry to read the context and repository link.",
    projects_loading_title: "Loading projects",
    projects_loading_desc: "Fetching data from /projects.json.",
    projects_error_title: "Could not load projects",
    retry: "Try again",
    filter_aria: "Filter projects by category",
    filter_all: "All",
    search_label: "Search projects or tools",
    search_placeholder: "e.g. KernelSU, WebUI, C",
    count_fmt_prefix: "Showing ",
    count_fmt_mid: " of ",
    count_fmt_suffix: " projects",
    empty_data_title: "No projects listed yet",
    empty_data_desc: "Add at least one entry in the projects array inside public/projects.json.",
    reload_data: "Reload data",
    empty_filter_title: "No matching projects",
    empty_filter_desc: "The current filter or search term returned no results. Reset filters to view everything.",
    reset_filters: "Reset filters",
    stack_aria: "Project stack",
    tech_filter_prefix: "Filter projects with ",
    read_summary: "Read summary",
    view_details: "View details",
    cap_title: "What I Work On",
    cap_lead: "Areas I handle regularly. Click any tag to filter related projects.",
    cap_loading_title: "Loading skills",
    cap_loading_desc: "Fetching data from /projects.json.",
    cap_error_title: "Skills unavailable",
    cap_error_desc: "This section appears once /projects.json finishes loading.",
    cap_empty_title: "No skills listed yet",
    cap_empty_desc: "Add entries to the capabilities array in public/projects.json.",
    cap_tags_aria: "Related technologies",
    notes_title: "Technical Notes",
    notes_lead: "Practical notes on building and safely testing a POCO X3 Pro custom kernel, plus structuring a KernelSU WebUI panel.",
    read_note: "Read note",
    about_title: "About & Background",
    about_loading_title: "Loading profile",
    about_loading_desc: "Fetching biography from /projects.json.",
    about_error_title: "Profile unavailable",
    about_error_desc: "Reload /projects.json to display biography and experience.",
    cv_fallback: "Download CV (PDF)",
    experience_title: "Background",
    experience_empty_title: "No entries yet",
    experience_empty_desc: "Add entries to the experience array in public/projects.json.",
    contact_title: "Contact",
    contact_lead: "Prepare a message draft using this form, then copy it or open it directly in your email app addressed to daluraziq2@gmail.com.",
    copy_email: "Copy email",
    email_copied: "Email copied.",
    email_not_active: "Not active",
    not_set: "[Not set]",
    err_summary_prefix: "Please fix ",
    err_summary_suffix: " fields before creating the draft.",
    label_name: "Name",
    placeholder_name: "Your name",
    err_name: "Enter at least 2 characters for your name.",
    placeholder_email: "email@example.com",
    err_email: "Enter a valid email address (e.g. name@domain.com).",
    label_subject: "Subject",
    placeholder_subject: "What would you like to discuss?",
    err_subject: "Enter at least 3 characters for the subject.",
    label_message: "Message",
    placeholder_message: "Write your question or topic here...",
    err_message: "Enter at least 10 characters for your message.",
    submit_draft: "Prepare draft",
    clear_form: "Clear",
    draft_heading: "Draft ready",
    draft_note: "This form does not send emails from a server. Copy the draft below or open it in your email app.",
    draft_subj_label: "Subject",
    draft_from_label: "From",
    copy_draft: "Copy draft",
    draft_copied: "Draft copied.",
    open_mail_app: "Open email app",
    dialog_close_project_aria: "Close project details",
    dialog_close_note_aria: "Close technical note",
    dialog_role: "Role",
    dialog_problem: "Problem",
    dialog_approach: "Approach",
    dialog_outcome: "Status & outcome",
    dialog_open_repo: "Open repository ↗",
    dialog_open_releases: "Releases ↗",
    dialog_open_demo: "Open demo ↗",
    dialog_open_full_image: "Open full size ↗",
    kernel_image_alt: "BakaSU screen on POCO X3 Pro running kernel 4.19.404-g30426637, Android 16, SuSFS v2.4.0, and SELinux Enforcing",
    kernel_video_alt: "Animated E404 Kernel banner for POCO X3 Pro (vayu)",
    webui_image_alt: "E404 Kernel R8 WebUI panel on POCO X3 Pro (vayu) with quick actions and live CPU and GPU monitoring",
    dialog_no_links: "Repository and demo links are not set yet.",
    dialog_read_article: "Read article ↗",
    dialog_no_article_link: "External article link is not set yet.",
    dialog_copy_link: "Copy link",
    dialog_link_copied: "Link copied.",
    active_label: "Active",
    video_pause: "Pause",
    video_play: "Play",
    video_pause_aria: "Pause banner video",
    video_play_aria: "Play banner video",
};

const COPY_JA: UiCopy = UiCopy {
    title_suffix: "POCO X3 Pro カスタムカーネル開発者",
    skip_link: "本文へ移動",
    nav_primary_aria: "メインナビゲーション",
    nav_mobile_aria: "モバイルナビゲーション",
    lang_aria: "言語を選択",
    menu: "メニュー",
    close: "閉じる",
    open_menu_aria: "メニューを開く",
    close_menu_aria: "メニューを閉じる",
    nav_work: "プロジェクト",
    nav_capabilities: "スキル",
    nav_notes: "技術メモ",
    nav_about: "プロフィール",
    nav_contact: "連絡先",
    cta_projects: "プロジェクトを見る",
    cta_contact: "連絡する",
    meta_stack: "構成: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "ホスティング: Vercel CDN",
    label_location: "拠点",
    label_availability: "状況",
    profile_photo_caption: "[プロフィール写真]",
    profile_photo_hint: "public/projects.json の avatar_url を設定",
    profile_placeholder_aria: "プロフィール写真のプレースホルダー",
    avatar_alt: "青いセダンの横に立つ Dalu Raziq Hidayatullah の写真",
    placeholder_badge: "仮データ",
    placeholder_note: " 一部の項目は現在仮データです。",
    projects_title: "プロジェクト一覧",
    projects_lead: "カテゴリやキーワード、技術タグで絞り込めます。各項目を開くと詳細とリポジトリのリンクを確認できます。",
    projects_loading_title: "プロジェクトを読み込み中",
    projects_loading_desc: "/projects.json からデータを取得しています。",
    projects_error_title: "データを読み込めませんでした",
    retry: "再試行",
    filter_aria: "カテゴリで絞り込み",
    filter_all: "すべて",
    search_label: "プロジェクト・技術を検索",
    search_placeholder: "例: KernelSU, WebUI, C",
    count_fmt_prefix: "",
    count_fmt_mid: " / ",
    count_fmt_suffix: " 件表示",
    empty_data_title: "プロジェクトがまだ登録されていません",
    empty_data_desc: "public/projects.json の projects 配列に追加してください。",
    reload_data: "再読み込み",
    empty_filter_title: "一致するプロジェクトがありません",
    empty_filter_desc: "条件に合う項目が見つかりませんでした。フィルタをリセットしてください。",
    reset_filters: "フィルタをリセット",
    stack_aria: "使用技術",
    tech_filter_prefix: "絞り込み: ",
    read_summary: "詳細を読む",
    view_details: "詳細を見る",
    cap_title: "対応分野",
    cap_lead: "普段取り組んでいる分野です。タグをクリックすると関連プロジェクトへ絞り込みます。",
    cap_loading_title: "スキルを読み込み中",
    cap_loading_desc: "/projects.json を取得しています。",
    cap_error_title: "スキル情報を表示できません",
    cap_error_desc: "/projects.json の読み込み完了後に表示されます。",
    cap_empty_title: "登録されたスキルはありません",
    cap_empty_desc: "public/projects.json の capabilities 配列に追加してください。",
    cap_tags_aria: "関連技術",
    notes_title: "技術メモ",
    notes_lead: "POCO X3 Pro カスタムカーネルのビルド・安全な検証手順と、KernelSU WebUI 設計に関するメモです。",
    read_note: "メモを読む",
    about_title: "プロフィール・経歴",
    about_loading_title: "プロフィールを読み込み中",
    about_loading_desc: "/projects.json を取得しています。",
    about_error_title: "プロフィールを表示できません",
    about_error_desc: "/projects.json を再読み込みしてください。",
    cv_fallback: "CVをダウンロード (PDF)",
    experience_title: "取り組み",
    experience_empty_title: "経歴がまだありません",
    experience_empty_desc: "public/projects.json の experience 配列に追加してください。",
    contact_title: "連絡先",
    contact_lead: "フォームからメッセージ下書きを作成できます。内容をコピーするか、daluraziq2@gmail.com 宛にメールアプリで開いてください。",
    copy_email: "メールをコピー",
    email_copied: "コピーしました。",
    email_not_active: "未設定",
    not_set: "[未設定]",
    err_summary_prefix: "下書きを作成する前に ",
    err_summary_suffix: " 件の入力内容を確認してください。",
    label_name: "お名前",
    placeholder_name: "お名前",
    err_name: "2文字以上で入力してください。",
    placeholder_email: "email@example.com",
    err_email: "有効なメールアドレスを入力してください。",
    label_subject: "件名",
    placeholder_subject: "ご用件や相談テーマ",
    err_subject: "3文字以上で入力してください。",
    label_message: "メッセージ",
    placeholder_message: "質問や連絡内容をご記入ください...",
    err_message: "10文字以上で入力してください。",
    submit_draft: "下書きを作成",
    clear_form: "クリア",
    draft_heading: "下書きができました",
    draft_note: "このフォームはサーバー送信を行いません。下書きをコピーするかメールアプリで開いてください。",
    draft_subj_label: "件名",
    draft_from_label: "差出人",
    copy_draft: "下書きをコピー",
    draft_copied: "下書きをコピーしました。",
    open_mail_app: "メールアプリで開く",
    dialog_close_project_aria: "詳細を閉じる",
    dialog_close_note_aria: "メモを閉じる",
    dialog_role: "担当",
    dialog_problem: "背景・課題",
    dialog_approach: "進め方",
    dialog_outcome: "状況・結果",
    dialog_open_repo: "リポジトリを開く ↗",
    dialog_open_releases: "リリース ↗",
    dialog_open_demo: "デモを開く ↗",
    dialog_open_full_image: "フルサイズで見る ↗",
    kernel_image_alt: "POCO X3 Pro 上で kernel 4.19.404-g30426637、Android 16、SuSFS v2.4.0、SELinux Enforcing が動作する BakaSU 画面",
    kernel_video_alt: "POCO X3 Pro (vayu) 向け E404 Kernel のアニメーションバナー",
    webui_image_alt: "POCO X3 Pro (vayu) の E404 Kernel R8 WebUI パネル（操作ボタンと CPU/GPU 監視）",
    dialog_no_links: "リポジトリとデモのリンクは未設定です。",
    dialog_read_article: "記事を読む ↗",
    dialog_no_article_link: "外部記事リンクは未設定です。",
    dialog_copy_link: "リンクをコピー",
    dialog_link_copied: "リンクをコピーしました。",
    active_label: "継続中",
    video_pause: "一時停止",
    video_play: "再生",
    video_pause_aria: "バナー動画を一時停止",
    video_play_aria: "バナー動画を再生",
};

const COPY_ZH: UiCopy = UiCopy {
    title_suffix: "POCO X3 Pro 第三方内核开发者",
    skip_link: "跳到主要内容",
    nav_primary_aria: "主导航",
    nav_mobile_aria: "移动端导航",
    lang_aria: "选择语言",
    menu: "菜单",
    close: "关闭",
    open_menu_aria: "打开菜单",
    close_menu_aria: "关闭菜单",
    nav_work: "项目",
    nav_capabilities: "技能",
    nav_notes: "笔记",
    nav_about: "关于",
    nav_contact: "联系",
    cta_projects: "查看项目",
    cta_contact: "联系我",
    meta_stack: "站点技术: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "托管平台: Vercel CDN",
    label_location: "地区",
    label_availability: "状态",
    profile_photo_caption: "[头像]",
    profile_photo_hint: "在 public/projects.json 中设置 avatar_url",
    profile_placeholder_aria: "头像占位符",
    avatar_alt: "Dalu Raziq Hidayatullah 站在蓝色轿车旁的合照",
    placeholder_badge: "草稿数据",
    placeholder_note: " 当前页面仍有部分临时信息。",
    projects_title: "项目列表",
    projects_lead: "可按分类、关键词或技术标签筛选，点击项目查看背景与仓库链接。",
    projects_loading_title: "正在加载项目",
    projects_loading_desc: "正在读取 /projects.json。",
    projects_error_title: "无法加载项目数据",
    retry: "重试",
    filter_aria: "按分类筛选项目",
    filter_all: "全部",
    search_label: "搜索项目或技术",
    search_placeholder: "例如: KernelSU, WebUI, C",
    count_fmt_prefix: "显示 ",
    count_fmt_mid: " / ",
    count_fmt_suffix: " 个项目",
    empty_data_title: "暂无项目",
    empty_data_desc: "请在 public/projects.json 的 projects 数组中添加项目。",
    reload_data: "重新加载",
    empty_filter_title: "没有匹配的项目",
    empty_filter_desc: "当前筛选条件下没有结果，请重置筛选查看全部内容。",
    reset_filters: "重置筛选",
    stack_aria: "项目技术栈",
    tech_filter_prefix: "按此标签筛选: ",
    read_summary: "查看简介",
    view_details: "查看详情",
    cap_title: "擅长方向",
    cap_lead: "我日常投入的技术范围，点击标签可筛选相关项目。",
    cap_loading_title: "正在加载技能",
    cap_loading_desc: "正在读取 /projects.json。",
    cap_error_title: "暂时无法显示技能",
    cap_error_desc: "等待 /projects.json 加载完成后会自动显示。",
    cap_empty_title: "暂无技能条目",
    cap_empty_desc: "请在 public/projects.json 的 capabilities 中添加内容。",
    cap_tags_aria: "相关技术",
    notes_title: "技术笔记",
    notes_lead: "关于 POCO X3 Pro 第三方内核编译测试流程以及 KernelSU WebUI 设计的记录。",
    read_note: "阅读笔记",
    about_title: "关于与经历",
    about_loading_title: "正在加载资料",
    about_loading_desc: "正在读取 /projects.json。",
    about_error_title: "暂时无法显示资料",
    about_error_desc: "请重新加载 /projects.json。",
    cv_fallback: "下载简历 (PDF)",
    experience_title: "经历",
    experience_empty_title: "暂无经历",
    experience_empty_desc: "请在 public/projects.json 的 experience 中添加记录。",
    contact_title: "联系方式",
    contact_lead: "可在右侧生成邮件草稿，然后复制或直接通过邮件应用发送至 daluraziq2@gmail.com。",
    copy_email: "复制邮箱",
    email_copied: "已复制邮箱。",
    email_not_active: "未启用",
    not_set: "[未填写]",
    err_summary_prefix: "生成草稿前请先修正 ",
    err_summary_suffix: " 项输入。",
    label_name: "称呼",
    placeholder_name: "您的姓名",
    err_name: "请输入至少 2 个字符。",
    placeholder_email: "email@example.com",
    err_email: "请输入有效的邮箱地址。",
    label_subject: "主题",
    placeholder_subject: "想沟通的话题",
    err_subject: "请输入至少 3 个字符。",
    label_message: "留言",
    placeholder_message: "请写下您的问题或合作想法...",
    err_message: "请输入至少 10 个字符。",
    submit_draft: "生成草稿",
    clear_form: "清空",
    draft_heading: "草稿已就绪",
    draft_note: "此表单不通过服务器自动发送邮件，请复制草稿或打开邮件应用发送。",
    draft_subj_label: "主题",
    draft_from_label: "发件人",
    copy_draft: "复制草稿",
    draft_copied: "草稿已复制。",
    open_mail_app: "打开邮件应用",
    dialog_close_project_aria: "关闭项目详情",
    dialog_close_note_aria: "关闭技术笔记",
    dialog_role: "角色",
    dialog_problem: "问题",
    dialog_approach: "做法",
    dialog_outcome: "进展",
    dialog_open_repo: "打开仓库 ↗",
    dialog_open_releases: "版本发布 ↗",
    dialog_open_demo: "打开演示 ↗",
    dialog_open_full_image: "查看原图 ↗",
    kernel_image_alt: "POCO X3 Pro 上运行 4.19.404-g30426637 内核、Android 16、SuSFS v2.4.0 与 SELinux Enforcing 的 BakaSU 界面",
    kernel_video_alt: "POCO X3 Pro (vayu) 的 E404 Kernel 动态横幅",
    webui_image_alt: "POCO X3 Pro (vayu) 的 E404 Kernel R8 WebUI 面板，显示快捷操作及 CPU/GPU 监控",
    dialog_no_links: "暂未填写仓库和演示链接。",
    dialog_read_article: "查看原文 ↗",
    dialog_no_article_link: "暂未填写外部文章链接。",
    dialog_copy_link: "复制链接",
    dialog_link_copied: "链接已复制。",
    active_label: "进行中",
    video_pause: "暂停",
    video_play: "播放",
    video_pause_aria: "暂停横幅视频",
    video_play_aria: "播放横幅视频",
};

const COPY_KO: UiCopy = UiCopy {
    title_suffix: "POCO X3 Pro 커스텀 커널 개발자",
    skip_link: "본문으로 이동",
    nav_primary_aria: "주요 메뉴",
    nav_mobile_aria: "모바일 메뉴",
    lang_aria: "언어 선택",
    menu: "메뉴",
    close: "닫기",
    open_menu_aria: "메뉴 열기",
    close_menu_aria: "메뉴 닫기",
    nav_work: "프로젝트",
    nav_capabilities: "분야",
    nav_notes: "노트",
    nav_about: "소개",
    nav_contact: "연락처",
    cta_projects: "프로젝트 보기",
    cta_contact: "문의하기",
    meta_stack: "구성: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "호스팅: Vercel CDN",
    label_location: "위치",
    label_availability: "상태",
    profile_photo_caption: "[프로필 사진]",
    profile_photo_hint: "public/projects.json의 avatar_url 설정",
    profile_placeholder_aria: "프로필 사진 자리표시자",
    avatar_alt: "파란색 세단 옆에 서 있는 Dalu Raziq Hidayatullah",
    placeholder_badge: "임시 데이터",
    placeholder_note: " 일부 항목은 임시 내용입니다.",
    projects_title: "프로젝트",
    projects_lead: "카테고리나 검색어, 기술 태그로 필터링할 수 있습니다. 항목을 누르면 상세 내용과 저장소 링크가 열립니다.",
    projects_loading_title: "프로젝트 불러오는 중",
    projects_loading_desc: "/projects.json 데이터를 가져오는 중입니다.",
    projects_error_title: "프로젝트를 불러오지 못했습니다",
    retry: "다시 시도",
    filter_aria: "카테고리 필터",
    filter_all: "전체",
    search_label: "프로젝트 또는 기술 검색",
    search_placeholder: "예: KernelSU, WebUI, C",
    count_fmt_prefix: "총 ",
    count_fmt_mid: "개 중 ",
    count_fmt_suffix: "개",
    empty_data_title: "등록된 프로젝트가 없습니다",
    empty_data_desc: "public/projects.json의 projects 배열에 항목을 추가해 주세요.",
    reload_data: "다시 불러오기",
    empty_filter_title: "조건에 맞는 프로젝트가 없습니다",
    empty_filter_desc: "필터를 초기화하면 전체 목록을 볼 수 있습니다.",
    reset_filters: "필터 초기화",
    stack_aria: "사용 기술",
    tech_filter_prefix: "태그 필터: ",
    read_summary: "요약 보기",
    view_details: "상세 보기",
    cap_title: "주요 작업 분야",
    cap_lead: "평소 집중해서 다루는 영역입니다. 태그를 누르면 관련 프로젝트로 이동합니다.",
    cap_loading_title: "분야 불러오는 중",
    cap_loading_desc: "/projects.json을 불러오는 중입니다.",
    cap_error_title: "분야 정보를 표시할 수 없습니다",
    cap_error_desc: "/projects.json 로드 후 자동으로 표시됩니다.",
    cap_empty_title: "등록된 항목이 없습니다",
    cap_empty_desc: "public/projects.json의 capabilities 배열을 확인해 주세요.",
    cap_tags_aria: "관련 기술",
    notes_title: "기술 노트",
    notes_lead: "POCO X3 Pro 커스텀 커널 빌드와 안전한 테스트, KernelSU WebUI 설계에 관한 기록입니다.",
    read_note: "노트 읽기",
    about_title: "소개 및 이력",
    about_loading_title: "프로필 불러오는 중",
    about_loading_desc: "/projects.json을 불러오는 중입니다.",
    about_error_title: "프로필을 표시할 수 없습니다",
    about_error_desc: "/projects.json을 다시 불러와 주세요.",
    cv_fallback: "이력서 다운로드 (PDF)",
    experience_title: "이력",
    experience_empty_title: "등록된 이력이 없습니다",
    experience_empty_desc: "public/projects.json의 experience 배열에 추가해 주세요.",
    contact_title: "연락처",
    contact_lead: "아래 양식으로 메시지 초안을 작성해 복사하거나 daluraziq2@gmail.com 주소로 메일 앱에서 바로 열 수 있습니다.",
    copy_email: "이메일 복사",
    email_copied: "이메일을 복사했습니다.",
    email_not_active: "비활성",
    not_set: "[미입력]",
    err_summary_prefix: "초안을 만들기 전에 ",
    err_summary_suffix: "개 항목을 확인해 주세요.",
    label_name: "이름",
    placeholder_name: "이름 입력",
    err_name: "이름은 2자 이상 입력해 주세요.",
    placeholder_email: "email@example.com",
    err_email: "올바른 이메일 주소를 입력해 주세요.",
    label_subject: "제목",
    placeholder_subject: "문의 주제",
    err_subject: "제목은 3자 이상 입력해 주세요.",
    label_message: "내용",
    placeholder_message: "질문이나 논의하고 싶은 내용을 적어 주세요...",
    err_message: "내용은 10자 이상 입력해 주세요.",
    submit_draft: "초안 만들기",
    clear_form: "지우기",
    draft_heading: "초안이 준비되었습니다",
    draft_note: "서버에서 자동 발송되지 않습니다. 초안을 복사하거나 메일 앱에서 열어 주세요.",
    draft_subj_label: "제목",
    draft_from_label: "보내는 사람",
    copy_draft: "초안 복사",
    draft_copied: "초안을 복사했습니다.",
    open_mail_app: "메일 앱 열기",
    dialog_close_project_aria: "상세 창 닫기",
    dialog_close_note_aria: "노트 닫기",
    dialog_role: "역할",
    dialog_problem: "배경",
    dialog_approach: "접근 방식",
    dialog_outcome: "현황",
    dialog_open_repo: "저장소 열기 ↗",
    dialog_open_releases: "릴리스 ↗",
    dialog_open_demo: "데모 열기 ↗",
    dialog_open_full_image: "원본 크기 보기 ↗",
    kernel_image_alt: "POCO X3 Pro에서 4.19.404-g30426637 커널, Android 16, SuSFS v2.4.0, SELinux Enforcing이 동작 중인 BakaSU 화면",
    kernel_video_alt: "POCO X3 Pro (vayu)용 E404 Kernel 애니메이션 배너",
    webui_image_alt: "POCO X3 Pro (vayu)의 E404 Kernel R8 WebUI 패널(빠른 동작과 CPU/GPU 모니터링)",
    dialog_no_links: "저장소 및 데모 링크가 아직 없습니다.",
    dialog_read_article: "원문 보기 ↗",
    dialog_no_article_link: "외부 글 링크가 아직 없습니다.",
    dialog_copy_link: "링크 복사",
    dialog_link_copied: "링크를 복사했습니다.",
    active_label: "진행 중",
    video_pause: "일시정지",
    video_play: "재생",
    video_pause_aria: "배너 영상 일시정지",
    video_play_aria: "배너 영상 재생",
};

const COPY_RU: UiCopy = UiCopy {
    title_suffix: "Разработчик кастомного ядра POCO X3 Pro",
    skip_link: "Перейти к содержимому",
    nav_primary_aria: "Основная навигация",
    nav_mobile_aria: "Мобильная навигация",
    lang_aria: "Выбор языка",
    menu: "Меню",
    close: "Закрыть",
    open_menu_aria: "Открыть меню",
    close_menu_aria: "Закрыть меню",
    nav_work: "Проекты",
    nav_capabilities: "Навыки",
    nav_notes: "Заметки",
    nav_about: "Обо мне",
    nav_contact: "Контакты",
    cta_projects: "Смотреть проекты",
    cta_contact: "Написать",
    meta_stack: "Стек сайта: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "Хостинг: Vercel CDN",
    label_location: "Город",
    label_availability: "Статус",
    profile_photo_caption: "[ФОТО ПРОФИЛЯ]",
    profile_photo_hint: "Укажите avatar_url в public/projects.json",
    profile_placeholder_aria: "Место для фото профиля",
    avatar_alt: "Dalu Raziq Hidayatullah рядом с синим седаном",
    placeholder_badge: "Черновик",
    placeholder_note: " Часть данных на странице пока временная.",
    projects_title: "Проекты",
    projects_lead: "Фильтруйте по категории, поиску или тегам технологий. Нажмите на проект, чтобы открыть описание и ссылку на репозиторий.",
    projects_loading_title: "Загрузка проектов",
    projects_loading_desc: "Получение данных из /projects.json.",
    projects_error_title: "Не удалось загрузить проекты",
    retry: "Повторить",
    filter_aria: "Фильтр по категориям",
    filter_all: "Все",
    search_label: "Поиск проектов или технологий",
    search_placeholder: "Например: KernelSU, WebUI, C",
    count_fmt_prefix: "Показано ",
    count_fmt_mid: " из ",
    count_fmt_suffix: "",
    empty_data_title: "Проектов пока нет",
    empty_data_desc: "Добавьте хотя бы одну запись в projects внутри public/projects.json.",
    reload_data: "Обновить",
    empty_filter_title: "Ничего не найдено",
    empty_filter_desc: "Сбросьте фильтр или запрос, чтобы снова увидеть все проекты.",
    reset_filters: "Сбросить",
    stack_aria: "Технологии проекта",
    tech_filter_prefix: "Фильтр по: ",
    read_summary: "Подробнее",
    view_details: "Открыть",
    cap_title: "Направления работы",
    cap_lead: "То, чем я занимаюсь регулярно. Нажмите на тег, чтобы отфильтровать проекты.",
    cap_loading_title: "Загрузка навыков",
    cap_loading_desc: "Получение данных из /projects.json.",
    cap_error_title: "Список недоступен",
    cap_error_desc: "Раздел появится после загрузки /projects.json.",
    cap_empty_title: "Записей пока нет",
    cap_empty_desc: "Добавьте элементы в capabilities в public/projects.json.",
    cap_tags_aria: "Связанные технологии",
    notes_title: "Технические заметки",
    notes_lead: "Рабочие заметки о сборке и безопасной проверке кастомного ядра POCO X3 Pro, а также об устройстве WebUI для KernelSU.",
    read_note: "Читать",
    about_title: "Обо мне и опыт",
    about_loading_title: "Загрузка профиля",
    about_loading_desc: "Получение данных из /projects.json.",
    about_error_title: "Профиль недоступен",
    about_error_desc: "Перезагрузите /projects.json.",
    cv_fallback: "Скачать резюме (PDF)",
    experience_title: "Опыт",
    experience_empty_title: "Записей пока нет",
    experience_empty_desc: "Добавьте записи в experience в public/projects.json.",
    contact_title: "Контакты",
    contact_lead: "Подготовьте черновик сообщения в форме: его можно скопировать или открыть сразу в почтовом клиенте для daluraziq2@gmail.com.",
    copy_email: "Копировать email",
    email_copied: "Email скопирован.",
    email_not_active: "Неактивно",
    not_set: "[Не указано]",
    err_summary_prefix: "Исправьте полей: ",
    err_summary_suffix: ", прежде чем создать черновик.",
    label_name: "Имя",
    placeholder_name: "Ваше имя",
    err_name: "Введите имя не короче 2 символов.",
    placeholder_email: "email@example.com",
    err_email: "Введите корректный адрес электронной почты.",
    label_subject: "Тема",
    placeholder_subject: "Тема сообщения",
    err_subject: "Введите тему не короче 3 символов.",
    label_message: "Сообщение",
    placeholder_message: "Опишите вопрос или задачу...",
    err_message: "Введите сообщение не короче 10 символов.",
    submit_draft: "Подготовить черновик",
    clear_form: "Очистить",
    draft_heading: "Черновик готов",
    draft_note: "Форма не отправляет письма с сервера. Скопируйте текст ниже или откройте почтовый клиент.",
    draft_subj_label: "Тема",
    draft_from_label: "От",
    copy_draft: "Копировать черновик",
    draft_copied: "Черновик скопирован.",
    open_mail_app: "Открыть почту",
    dialog_close_project_aria: "Закрыть описание проекта",
    dialog_close_note_aria: "Закрыть заметку",
    dialog_role: "Роль",
    dialog_problem: "Задача",
    dialog_approach: "Подход",
    dialog_outcome: "Статус",
    dialog_open_repo: "Репозиторий ↗",
    dialog_open_releases: "Релизы ↗",
    dialog_open_demo: "Демо ↗",
    dialog_open_full_image: "Полный размер ↗",
    kernel_image_alt: "Экран BakaSU на POCO X3 Pro с ядром 4.19.404-g30426637, Android 16, SuSFS v2.4.0 и SELinux Enforcing",
    kernel_video_alt: "Анимированный баннер E404 Kernel для POCO X3 Pro (vayu)",
    webui_image_alt: "Панель WebUI E404 Kernel R8 на POCO X3 Pro (vayu) с быстрыми действиями и мониторингом CPU и GPU",
    dialog_no_links: "Ссылки на репозиторий и демо пока не указаны.",
    dialog_read_article: "Читать полностью ↗",
    dialog_no_article_link: "Ссылка на внешнюю статью пока не указана.",
    dialog_copy_link: "Копировать ссылку",
    dialog_link_copied: "Ссылка скопирована.",
    active_label: "Активно",
    video_pause: "Пауза",
    video_play: "Пуск",
    video_pause_aria: "Поставить видео на паузу",
    video_play_aria: "Воспроизвести видео",
};

const COPY_ES: UiCopy = UiCopy {
    title_suffix: "Desarrollador de kernel personalizado POCO X3 Pro",
    skip_link: "Ir al contenido principal",
    nav_primary_aria: "Navegación principal",
    nav_mobile_aria: "Navegación móvil",
    lang_aria: "Elegir idioma",
    menu: "Menú",
    close: "Cerrar",
    open_menu_aria: "Abrir menú",
    close_menu_aria: "Cerrar menú",
    nav_work: "Proyectos",
    nav_capabilities: "Habilidades",
    nav_notes: "Notas",
    nav_about: "Sobre mí",
    nav_contact: "Contacto",
    cta_projects: "Ver proyectos",
    cta_contact: "Escribir mensaje",
    meta_stack: "Sitio hecho con: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "Hosting: Vercel CDN",
    label_location: "Ubicación",
    label_availability: "Estado",
    profile_photo_caption: "[FOTO DE PERFIL]",
    profile_photo_hint: "Configura avatar_url en public/projects.json",
    profile_placeholder_aria: "Marcador de foto de perfil",
    avatar_alt: "Dalu Raziq Hidayatullah junto a un sedán azul",
    placeholder_badge: "Borrador",
    placeholder_note: " Algunos datos todavía son temporales.",
    projects_title: "Proyectos",
    projects_lead: "Filtra por categoría, palabra clave o etiqueta técnica. Abre un proyecto para ver los detalles y el enlace al repositorio.",
    projects_loading_title: "Cargando proyectos",
    projects_loading_desc: "Obteniendo datos desde /projects.json.",
    projects_error_title: "No se pudieron cargar los proyectos",
    retry: "Reintentar",
    filter_aria: "Filtrar por categoría",
    filter_all: "Todos",
    search_label: "Buscar proyectos o tecnologías",
    search_placeholder: "Ej.: KernelSU, WebUI, C",
    count_fmt_prefix: "Mostrando ",
    count_fmt_mid: " de ",
    count_fmt_suffix: " proyectos",
    empty_data_title: "Todavía no hay proyectos",
    empty_data_desc: "Agrega al menos un proyecto en el arreglo projects de public/projects.json.",
    reload_data: "Recargar",
    empty_filter_title: "Sin resultados",
    empty_filter_desc: "No hay proyectos que coincidan. Reinicia los filtros para ver todo.",
    reset_filters: "Reiniciar filtros",
    stack_aria: "Tecnologías del proyecto",
    tech_filter_prefix: "Filtrar por ",
    read_summary: "Ver resumen",
    view_details: "Ver detalles",
    cap_title: "En qué trabajo",
    cap_lead: "Áreas que manejo con frecuencia. Haz clic en una etiqueta para filtrar proyectos.",
    cap_loading_title: "Cargando habilidades",
    cap_loading_desc: "Obteniendo datos desde /projects.json.",
    cap_error_title: "No disponible por ahora",
    cap_error_desc: "Esta sección aparecerá cuando cargue /projects.json.",
    cap_empty_title: "Sin entradas aún",
    cap_empty_desc: "Agrega elementos en capabilities dentro de public/projects.json.",
    cap_tags_aria: "Tecnologías relacionadas",
    notes_title: "Notas técnicas",
    notes_lead: "Notas prácticas sobre compilación y pruebas seguras del kernel de POCO X3 Pro, y diseño de un WebUI para KernelSU.",
    read_note: "Leer nota",
    about_title: "Sobre mí y experiencia",
    about_loading_title: "Cargando perfil",
    about_loading_desc: "Obteniendo datos desde /projects.json.",
    about_error_title: "Perfil no disponible",
    about_error_desc: "Recarga /projects.json para ver la biografía.",
    cv_fallback: "Descargar CV (PDF)",
    experience_title: "Trayectoria",
    experience_empty_title: "Sin entradas aún",
    experience_empty_desc: "Agrega elementos en experience dentro de public/projects.json.",
    contact_title: "Contacto",
    contact_lead: "Prepara un borrador aquí y cópialo o ábrelo en tu aplicación de correo dirigido a daluraziq2@gmail.com.",
    copy_email: "Copiar correo",
    email_copied: "Correo copiado.",
    email_not_active: "No activo",
    not_set: "[Sin definir]",
    err_summary_prefix: "Corrige ",
    err_summary_suffix: " campos antes de generar el borrador.",
    label_name: "Nombre",
    placeholder_name: "Tu nombre",
    err_name: "Escribe un nombre de al menos 2 caracteres.",
    placeholder_email: "email@example.com",
    err_email: "Introduce una dirección de correo válida.",
    label_subject: "Asunto",
    placeholder_subject: "Tema a conversar",
    err_subject: "Escribe al menos 3 caracteres en el asunto.",
    label_message: "Mensaje",
    placeholder_message: "Escribe tu consulta o comentario...",
    err_message: "Escribe al menos 10 caracteres en el mensaje.",
    submit_draft: "Preparar borrador",
    clear_form: "Limpiar",
    draft_heading: "Borrador listo",
    draft_note: "Este formulario no envía correos desde un servidor. Copia el texto o ábrelo en tu correo.",
    draft_subj_label: "Asunto",
    draft_from_label: "De",
    copy_draft: "Copiar borrador",
    draft_copied: "Borrador copiado.",
    open_mail_app: "Abrir correo",
    dialog_close_project_aria: "Cerrar detalles",
    dialog_close_note_aria: "Cerrar nota",
    dialog_role: "Rol",
    dialog_problem: "Problema",
    dialog_approach: "Enfoque",
    dialog_outcome: "Estado",
    dialog_open_repo: "Abrir repositorio ↗",
    dialog_open_releases: "Lanzamientos ↗",
    dialog_open_demo: "Abrir demo ↗",
    dialog_open_full_image: "Ver tamaño completo ↗",
    kernel_image_alt: "Pantalla de BakaSU en POCO X3 Pro con kernel 4.19.404-g30426637, Android 16, SuSFS v2.4.0 y SELinux Enforcing",
    kernel_video_alt: "Banner animado de E404 Kernel para POCO X3 Pro (vayu)",
    webui_image_alt: "Panel WebUI E404 Kernel R8 en POCO X3 Pro (vayu) con acciones rápidas y monitor de CPU y GPU",
    dialog_no_links: "Los enlaces de repositorio y demo aún no están definidos.",
    dialog_read_article: "Leer artículo ↗",
    dialog_no_article_link: "El enlace externo aún no está definido.",
    dialog_copy_link: "Copiar enlace",
    dialog_link_copied: "Enlace copiado.",
    active_label: "Activo",
    video_pause: "Pausar",
    video_play: "Reproducir",
    video_pause_aria: "Pausar video del banner",
    video_play_aria: "Reproducir video del banner",
};

const COPY_PT: UiCopy = UiCopy {
    title_suffix: "Desenvolvedor de kernel custom POCO X3 Pro",
    skip_link: "Ir para o conteúdo principal",
    nav_primary_aria: "Navegação principal",
    nav_mobile_aria: "Navegação móvel",
    lang_aria: "Escolher idioma",
    menu: "Menu",
    close: "Fechar",
    open_menu_aria: "Abrir menu",
    close_menu_aria: "Fechar menu",
    nav_work: "Projetos",
    nav_capabilities: "Áreas",
    nav_notes: "Notas",
    nav_about: "Sobre",
    nav_contact: "Contato",
    cta_projects: "Ver projetos",
    cta_contact: "Entrar em contato",
    meta_stack: "Site feito em: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "Hospedagem: Vercel CDN",
    label_location: "Local",
    label_availability: "Status",
    profile_photo_caption: "[FOTO DE PERFIL]",
    profile_photo_hint: "Defina avatar_url em public/projects.json",
    profile_placeholder_aria: "Espaço para foto de perfil",
    avatar_alt: "Dalu Raziq Hidayatullah ao lado de um sedã azul",
    placeholder_badge: "Rascunho",
    placeholder_note: " Alguns itens ainda são temporários.",
    projects_title: "Projetos",
    projects_lead: "Filtre por categoria, busca ou tag técnica. Abra qualquer projeto para ver os detalhes e o link do repositório.",
    projects_loading_title: "Carregando projetos",
    projects_loading_desc: "Buscando dados em /projects.json.",
    projects_error_title: "Não foi possível carregar os projetos",
    retry: "Tentar novamente",
    filter_aria: "Filtrar por categoria",
    filter_all: "Todos",
    search_label: "Buscar projetos ou tecnologias",
    search_placeholder: "Ex.: KernelSU, WebUI, C",
    count_fmt_prefix: "Mostrando ",
    count_fmt_mid: " de ",
    count_fmt_suffix: " projetos",
    empty_data_title: "Nenhum projeto cadastrado ainda",
    empty_data_desc: "Adicione ao menos um item em projects no arquivo public/projects.json.",
    reload_data: "Recarregar",
    empty_filter_title: "Nenhum projeto encontrado",
    empty_filter_desc: "Limpe os filtros para ver a lista completa.",
    reset_filters: "Limpar filtros",
    stack_aria: "Tecnologias do projeto",
    tech_filter_prefix: "Filtrar por ",
    read_summary: "Ver resumo",
    view_details: "Ver detalhes",
    cap_title: "No que trabalho",
    cap_lead: "Áreas que acompanho no dia a dia. Clique em uma tag para filtrar projetos relacionados.",
    cap_loading_title: "Carregando áreas",
    cap_loading_desc: "Buscando dados em /projects.json.",
    cap_error_title: "Indisponível no momento",
    cap_error_desc: "Esta seção aparece assim que /projects.json carregar.",
    cap_empty_title: "Nenhuma área cadastrada",
    cap_empty_desc: "Adicione itens em capabilities no arquivo public/projects.json.",
    cap_tags_aria: "Tecnologias relacionadas",
    notes_title: "Notas técnicas",
    notes_lead: "Notas práticas sobre compilação e testes seguros do kernel do POCO X3 Pro, além de WebUI para KernelSU.",
    read_note: "Ler nota",
    about_title: "Sobre e experiência",
    about_loading_title: "Carregando perfil",
    about_loading_desc: "Buscando dados em /projects.json.",
    about_error_title: "Perfil indisponível",
    about_error_desc: "Recarregue /projects.json para exibir a biografia.",
    cv_fallback: "Baixar CV (PDF)",
    experience_title: "Experiência",
    experience_empty_title: "Nenhum item ainda",
    experience_empty_desc: "Adicione entradas em experience no arquivo public/projects.json.",
    contact_title: "Contato",
    contact_lead: "Prepare um rascunho aqui para copiar ou abrir diretamente no seu aplicativo de e-mail para daluraziq2@gmail.com.",
    copy_email: "Copiar e-mail",
    email_copied: "E-mail copiado.",
    email_not_active: "Inativo",
    not_set: "[Não definido]",
    err_summary_prefix: "Corrija ",
    err_summary_suffix: " campos antes de gerar o rascunho.",
    label_name: "Nome",
    placeholder_name: "Seu nome",
    err_name: "Informe pelo menos 2 caracteres.",
    placeholder_email: "email@example.com",
    err_email: "Informe um e-mail válido.",
    label_subject: "Assunto",
    placeholder_subject: "Tema da mensagem",
    err_subject: "Informe pelo menos 3 caracteres no assunto.",
    label_message: "Mensagem",
    placeholder_message: "Escreva sua dúvida ou assunto aqui...",
    err_message: "Escreva pelo menos 10 caracteres.",
    submit_draft: "Preparar rascunho",
    clear_form: "Limpar",
    draft_heading: "Rascunho pronto",
    draft_note: "Este formulário não envia e-mails pelo servidor. Copie o texto ou abra no seu app de e-mail.",
    draft_subj_label: "Assunto",
    draft_from_label: "De",
    copy_draft: "Copiar rascunho",
    draft_copied: "Rascunho copiado.",
    open_mail_app: "Abrir e-mail",
    dialog_close_project_aria: "Fechar detalhes",
    dialog_close_note_aria: "Fechar nota",
    dialog_role: "Função",
    dialog_problem: "Contexto",
    dialog_approach: "Abordagem",
    dialog_outcome: "Status",
    dialog_open_repo: "Abrir repositório ↗",
    dialog_open_releases: "Versões ↗",
    dialog_open_demo: "Abrir demo ↗",
    dialog_open_full_image: "Ver tamanho real ↗",
    kernel_image_alt: "Tela do BakaSU no POCO X3 Pro com kernel 4.19.404-g30426637, Android 16, SuSFS v2.4.0 e SELinux Enforcing",
    kernel_video_alt: "Banner animado do E404 Kernel para POCO X3 Pro (vayu)",
    webui_image_alt: "Painel WebUI E404 Kernel R8 no POCO X3 Pro (vayu) com ações rápidas e monitoramento de CPU e GPU",
    dialog_no_links: "Links de repositório e demo ainda não definidos.",
    dialog_read_article: "Ler artigo ↗",
    dialog_no_article_link: "Link externo ainda não definido.",
    dialog_copy_link: "Copiar link",
    dialog_link_copied: "Link copiado.",
    active_label: "Ativo",
    video_pause: "Pausar",
    video_play: "Reproduzir",
    video_pause_aria: "Pausar vídeo do banner",
    video_play_aria: "Reproduzir vídeo do banner",
};

const COPY_DE: UiCopy = UiCopy {
    title_suffix: "POCO X3 Pro Custom-Kernel-Entwickler",
    skip_link: "Zum Hauptinhalt springen",
    nav_primary_aria: "Hauptnavigation",
    nav_mobile_aria: "Mobile Navigation",
    lang_aria: "Sprache wählen",
    menu: "Menü",
    close: "Schließen",
    open_menu_aria: "Menü öffnen",
    close_menu_aria: "Menü schließen",
    nav_work: "Projekte",
    nav_capabilities: "Bereiche",
    nav_notes: "Notizen",
    nav_about: "Über mich",
    nav_contact: "Kontakt",
    cta_projects: "Projekte ansehen",
    cta_contact: "Kontakt",
    meta_stack: "Website: Rust + Leptos 0.8 (WASM)",
    meta_hosting: "Hosting: Vercel CDN",
    label_location: "Ort",
    label_availability: "Status",
    profile_photo_caption: "[PROFILBILD]",
    profile_photo_hint: "avatar_url in public/projects.json eintragen",
    profile_placeholder_aria: "Platzhalter für Profilbild",
    avatar_alt: "Dalu Raziq Hidayatullah neben einer blauen Limousine",
    placeholder_badge: "Entwurf",
    placeholder_note: " Einige Angaben sind noch vorläufig.",
    projects_title: "Projekte",
    projects_lead: "Nach Kategorie, Suchbegriff oder Tag filtern. Ein Klick auf ein Projekt zeigt Details und den Repository-Link.",
    projects_loading_title: "Projekte werden geladen",
    projects_loading_desc: "Daten werden aus /projects.json abgerufen.",
    projects_error_title: "Projekte konnten nicht geladen werden",
    retry: "Erneut versuchen",
    filter_aria: "Nach Kategorie filtern",
    filter_all: "Alle",
    search_label: "Projekte oder Technologien suchen",
    search_placeholder: "z. B. KernelSU, WebUI, C",
    count_fmt_prefix: "",
    count_fmt_mid: " von ",
    count_fmt_suffix: " Projekten",
    empty_data_title: "Noch keine Projekte eingetragen",
    empty_data_desc: "Mindestens einen Eintrag in projects in public/projects.json ergänzen.",
    reload_data: "Neu laden",
    empty_filter_title: "Keine Treffer",
    empty_filter_desc: "Filter zurücksetzen, um alle Projekte wieder anzuzeigen.",
    reset_filters: "Filter zurücksetzen",
    stack_aria: "Technologien",
    tech_filter_prefix: "Filtern nach ",
    read_summary: "Kurzinfo lesen",
    view_details: "Details",
    cap_title: "Schwerpunkte",
    cap_lead: "Bereiche, an denen ich regelmäßig arbeite. Ein Klick auf ein Tag filtert passende Projekte.",
    cap_loading_title: "Bereiche werden geladen",
    cap_loading_desc: "Daten werden aus /projects.json abgerufen.",
    cap_error_title: "Derzeit nicht verfügbar",
    cap_error_desc: "Dieser Abschnitt erscheint, sobald /projects.json geladen ist.",
    cap_empty_title: "Noch keine Einträge",
    cap_empty_desc: "Einträge in capabilities in public/projects.json ergänzen.",
    cap_tags_aria: "Verwandte Technologien",
    notes_title: "Technische Notizen",
    notes_lead: "Praxisnahe Notizen zu Build und sicherem Testen eines POCO X3 Pro Custom-Kernels sowie zur KernelSU-WebUI.",
    read_note: "Notiz lesen",
    about_title: "Über mich & Erfahrung",
    about_loading_title: "Profil wird geladen",
    about_loading_desc: "Daten werden aus /projects.json abgerufen.",
    about_error_title: "Profil nicht verfügbar",
    about_error_desc: "/projects.json neu laden.",
    cv_fallback: "Lebenslauf laden (PDF)",
    experience_title: "Hintergrund",
    experience_empty_title: "Noch keine Einträge",
    experience_empty_desc: "Einträge in experience in public/projects.json ergänzen.",
    contact_title: "Kontakt",
    contact_lead: "Erstellen Sie hier einen Nachrichtenentwurf. Kopieren Sie ihn oder öffnen Sie ihn direkt in Ihrem Mailprogramm an daluraziq2@gmail.com.",
    copy_email: "E-Mail kopieren",
    email_copied: "E-Mail kopiert.",
    email_not_active: "Nicht aktiv",
    not_set: "[Offen]",
    err_summary_prefix: "Bitte korrigieren Sie ",
    err_summary_suffix: " Felder.",
    label_name: "Name",
    placeholder_name: "Ihr Name",
    err_name: "Bitte mindestens 2 Zeichen eingeben.",
    placeholder_email: "email@example.com",
    err_email: "Bitte eine gültige E-Mail-Adresse eingeben.",
    label_subject: "Betreff",
    placeholder_subject: "Thema der Nachricht",
    err_subject: "Bitte mindestens 3 Zeichen eingeben.",
    label_message: "Nachricht",
    placeholder_message: "Frage oder Anliegen hier eintragen...",
    err_message: "Bitte mindestens 10 Zeichen eingeben.",
    submit_draft: "Entwurf erstellen",
    clear_form: "Leeren",
    draft_heading: "Entwurf bereit",
    draft_note: "Das Formular sendet keine Mails über einen Server. Text kopieren oder im Mailprogramm öffnen.",
    draft_subj_label: "Betreff",
    draft_from_label: "Von",
    copy_draft: "Entwurf kopieren",
    draft_copied: "Entwurf kopiert.",
    open_mail_app: "Mailprogramm öffnen",
    dialog_close_project_aria: "Details schließen",
    dialog_close_note_aria: "Notiz schließen",
    dialog_role: "Rolle",
    dialog_problem: "Problem",
    dialog_approach: "Vorgehen",
    dialog_outcome: "Stand",
    dialog_open_repo: "Repository öffnen ↗",
    dialog_open_releases: "Releases ↗",
    dialog_open_demo: "Demo öffnen ↗",
    dialog_open_full_image: "In voller Größe öffnen ↗",
    kernel_image_alt: "BakaSU-Ansicht auf dem POCO X3 Pro mit Kernel 4.19.404-g30426637, Android 16, SuSFS v2.4.0 und SELinux Enforcing",
    kernel_video_alt: "Animiertes E404-Kernel-Banner für POCO X3 Pro (vayu)",
    webui_image_alt: "E404 Kernel R8 WebUI auf dem POCO X3 Pro (vayu) mit Schnellaktionen sowie CPU- und GPU-Überwachung",
    dialog_no_links: "Repository- und Demo-Links sind noch nicht eingetragen.",
    dialog_read_article: "Artikel öffnen ↗",
    dialog_no_article_link: "Externer Artikel-Link ist noch nicht eingetragen.",
    dialog_copy_link: "Link kopieren",
    dialog_link_copied: "Link kopiert.",
    active_label: "Aktiv",
    video_pause: "Pause",
    video_play: "Start",
    video_pause_aria: "Banner-Video pausieren",
    video_play_aria: "Banner-Video abspielen",
};

const COPY_FR: UiCopy = UiCopy {
    title_suffix: "Développeur kernel personnalisé POCO X3 Pro",
    skip_link: "Aller au contenu principal",
    nav_primary_aria: "Navigation principale",
    nav_mobile_aria: "Navigation mobile",
    lang_aria: "Choisir la langue",
    menu: "Menu",
    close: "Fermer",
    open_menu_aria: "Ouvrir le menu",
    close_menu_aria: "Fermer le menu",
    nav_work: "Projets",
    nav_capabilities: "Domaines",
    nav_notes: "Notes",
    nav_about: "À propos",
    nav_contact: "Contact",
    cta_projects: "Voir les projets",
    cta_contact: "Me contacter",
    meta_stack: "Site : Rust + Leptos 0.8 (WASM)",
    meta_hosting: "Hébergement : Vercel CDN",
    label_location: "Ville",
    label_availability: "Statut",
    profile_photo_caption: "[PHOTO DE PROFIL]",
    profile_photo_hint: "Renseignez avatar_url dans public/projects.json",
    profile_placeholder_aria: "Emplacement photo de profil",
    avatar_alt: "Dalu Raziq Hidayatullah à côté d'une berline bleue",
    placeholder_badge: "Brouillon",
    placeholder_note: " Certaines informations sont encore temporaires.",
    projects_title: "Projets",
    projects_lead: "Filtrez par catégorie, mot-clé ou tag technique. Ouvrez un projet pour consulter les détails et le dépôt.",
    projects_loading_title: "Chargement des projets",
    projects_loading_desc: "Lecture de /projects.json en cours.",
    projects_error_title: "Impossible de charger les projets",
    retry: "Réessayer",
    filter_aria: "Filtrer par catégorie",
    filter_all: "Tous",
    search_label: "Rechercher un projet ou une technologie",
    search_placeholder: "Ex. : KernelSU, WebUI, C",
    count_fmt_prefix: "Affichage de ",
    count_fmt_mid: " sur ",
    count_fmt_suffix: " projets",
    empty_data_title: "Aucun projet pour le moment",
    empty_data_desc: "Ajoutez au moins un projet dans projects dans public/projects.json.",
    reload_data: "Recharger",
    empty_filter_title: "Aucun résultat",
    empty_filter_desc: "Réinitialisez les filtres pour afficher tous les projets.",
    reset_filters: "Réinitialiser",
    stack_aria: "Technologies du projet",
    tech_filter_prefix: "Filtrer par ",
    read_summary: "Lire le résumé",
    view_details: "Voir les détails",
    cap_title: "Domaines de travail",
    cap_lead: "Ce que je pratique régulièrement. Cliquez sur un tag pour filtrer les projets associés.",
    cap_loading_title: "Chargement des domaines",
    cap_loading_desc: "Lecture de /projects.json en cours.",
    cap_error_title: "Indisponible pour le moment",
    cap_error_desc: "Cette section apparaîtra après le chargement de /projects.json.",
    cap_empty_title: "Aucune entrée",
    cap_empty_desc: "Ajoutez des entrées dans capabilities dans public/projects.json.",
    cap_tags_aria: "Technologies associées",
    notes_title: "Notes techniques",
    notes_lead: "Notes pratiques sur la compilation et les tests prudents du kernel POCO X3 Pro, ainsi que sur le WebUI KernelSU.",
    read_note: "Lire la note",
    about_title: "À propos et parcours",
    about_loading_title: "Chargement du profil",
    about_loading_desc: "Lecture de /projects.json en cours.",
    about_error_title: "Profil indisponible",
    about_error_desc: "Rechargez /projects.json pour afficher le profil.",
    cv_fallback: "Télécharger le CV (PDF)",
    experience_title: "Parcours",
    experience_empty_title: "Aucune entrée",
    experience_empty_desc: "Ajoutez des entrées dans experience dans public/projects.json.",
    contact_title: "Contact",
    contact_lead: "Préparez un brouillon avec ce formulaire, puis copiez-le ou ouvrez-le dans votre messagerie à destination de daluraziq2@gmail.com.",
    copy_email: "Copier l'e-mail",
    email_copied: "E-mail copié.",
    email_not_active: "Inactif",
    not_set: "[Non défini]",
    err_summary_prefix: "Veuillez corriger ",
    err_summary_suffix: " champs avant de créer le brouillon.",
    label_name: "Nom",
    placeholder_name: "Votre nom",
    err_name: "Saisissez au moins 2 caractères.",
    placeholder_email: "email@example.com",
    err_email: "Saisissez une adresse e-mail valide.",
    label_subject: "Objet",
    placeholder_subject: "Sujet de discussion",
    err_subject: "Saisissez au moins 3 caractères.",
    label_message: "Message",
    placeholder_message: "Écrivez votre question ou votre message...",
    err_message: "Saisissez au moins 10 caractères.",
    submit_draft: "Préparer le brouillon",
    clear_form: "Effacer",
    draft_heading: "Brouillon prêt",
    draft_note: "Ce formulaire n'envoie pas de mail depuis un serveur. Copiez le texte ou ouvrez votre messagerie.",
    draft_subj_label: "Objet",
    draft_from_label: "De",
    copy_draft: "Copier le brouillon",
    draft_copied: "Brouillon copié.",
    open_mail_app: "Ouvrir la messagerie",
    dialog_close_project_aria: "Fermer les détails",
    dialog_close_note_aria: "Fermer la note",
    dialog_role: "Rôle",
    dialog_problem: "Problème",
    dialog_approach: "Approche",
    dialog_outcome: "Statut",
    dialog_open_repo: "Ouvrir le dépôt ↗",
    dialog_open_releases: "Versions ↗",
    dialog_open_demo: "Ouvrir la démo ↗",
    dialog_open_full_image: "Ouvrir en taille réelle ↗",
    kernel_image_alt: "Écran BakaSU sur POCO X3 Pro avec kernel 4.19.404-g30426637, Android 16, SuSFS v2.4.0 et SELinux Enforcing",
    kernel_video_alt: "Bannière animée E404 Kernel pour POCO X3 Pro (vayu)",
    webui_image_alt: "Panneau WebUI E404 Kernel R8 sur POCO X3 Pro (vayu) avec actions rapides et suivi CPU et GPU",
    dialog_no_links: "Les liens du dépôt et de la démo ne sont pas encore définis.",
    dialog_read_article: "Lire l'article ↗",
    dialog_no_article_link: "Le lien externe n'est pas encore défini.",
    dialog_copy_link: "Copier le lien",
    dialog_link_copied: "Lien copié.",
    active_label: "Actif",
    video_pause: "Pause",
    video_play: "Lire",
    video_pause_aria: "Mettre la bannière en pause",
    video_play_aria: "Lire la vidéo de bannière",
};

// Localize the known portfolio entries while leaving ID straight from public/projects.json.
pub fn localize_data(data: &PortfolioData, lang: Lang) -> PortfolioData {
    if lang == Lang::Id {
        return data.clone();
    }
    let mut out = data.clone();
    let c = copy(lang);
    out.profile.avatar_alt = Some(c.avatar_alt.to_string());
    if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
        p.image_alt = Some(c.kernel_image_alt.to_string());
        p.video_alt = Some(c.kernel_video_alt.to_string());
    }
    if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
        p.image_alt = Some(c.webui_image_alt.to_string());
    }

    match lang {
        Lang::Id => unreachable!(),
        Lang::En => {
            out.profile.role = "POCO X3 Pro Custom Kernel Developer".into();
            out.profile.availability = "Focused on custom kernel work".into();
            out.profile.hero_headline = "Building a custom kernel for POCO X3 Pro and a KernelSU WebUI panel.".into();
            out.profile.hero_summary = "I am a developer from Surabaya working on POCO X3 Pro custom kernel builds and testing, alongside a KernelSU-based WebUI for device management.".into();
            out.profile.bio_paragraphs = vec![
                "I am Dalu Raziq Hidayatullah, a developer based in Surabaya. My main focus right now is maintaining and testing a custom kernel for the POCO X3 Pro.".into(),
                "Alongside kernel work, I also build a KernelSU-based WebUI panel so everyday device settings are easier to manage from one place.".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into();
                p.role = "Custom Kernel Developer".into();
                p.summary = "Development, configuration, builds, and daily testing of a custom kernel for POCO X3 Pro (vayu) based on 4.19.404-g30426637 on Android 16 with SuSFS v2.4.0.".into();
                p.problem = "Adjusting kernel configuration and behavior to fit daily usage on the POCO X3 Pro.".into();
                p.approach = "Setting up the kernel build toolchain, applying configuration changes step by step, and testing each build on the device with a boot image backup.".into();
                p.outcome = "Actively maintained. BakaSU screenshot shows kernel 4.19.404-g30426637 running on Android 16 with SuSFS v2.4.0 and SELinux Enforcing. Source code and releases are on GitHub.".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "KernelSU WebUI Control".into();
                p.year = c.active_label.into();
                p.role = "WebUI & System Integration Developer".into();
                p.summary = "E404 Kernel R8 web panel on top of KernelSU to manage a POCO X3 Pro (vayu) from one place.".into();
                p.problem = "Running the same shell commands repeatedly is inconvenient and easy to mistype.".into();
                p.approach = "Built with quick actions (System Check, Export Log, Update, Reload), tabs for Home, Network, Power, Display, Bench, and Update, plus live CPU cluster and Adreno 640 monitoring.".into();
                p.outcome = "Used for KernelSU-based device management with root status, SELinux Enforcing, temperatures, and uptime visible directly. Source code and releases are on GitHub.".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Android Custom Kernel".into(); cap.description = "Configuration, compilation, kernel source upkeep, and boot testing on POCO X3 Pro.".into(); }
                    "02" => { cap.area = "KernelSU Integration".into(); cap.description = "Structuring KernelSU-based device workflows with clear separation between UI controls and system commands.".into(); }
                    "03" => { cap.area = "Device Control WebUI".into(); cap.description = "Building lightweight web panels so settings are easy to reach and status changes stay clear.".into(); }
                    "04" => { cap.area = "Testing & Maintenance".into(); cap.description = "Keeping boot image backups before flashing, tracking configuration changes, and documenting test results.".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "Build and Safe Testing Workflow for POCO X3 Pro Kernel".into();
                n.date = c.active_label.into();
                n.summary = "Basic steps before and after flashing a freshly compiled kernel to a test device.".into();
                n.content = vec![
                    "Each configuration change or patch is tested incrementally so boot or stability issues are easier to trace.".into(),
                    "A stock boot image backup is kept before flashing a new build so the device can be recovered quickly if a test fails.".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "Designing a KernelSU-Based Control WebUI".into();
                n.date = c.active_label.into();
                n.summary = "Short notes on separating the web control layer from system shell scripts.".into();
                n.content = vec![
                    "The WebUI exposes common settings cleanly so users do not need to type long shell commands each time.".into(),
                    "Input validation and clear status output after each command help avoid misconfiguration and speed up troubleshooting.".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "POCO X3 Pro Custom Kernel Developer".into(); e.organization = "Independent Project".into();
                e.summary = "Handling configuration, compilation, and testing for a POCO X3 Pro custom kernel.".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "KernelSU WebUI Control Developer".into(); e.organization = "Independent Project".into();
                e.summary = "Building a KernelSU-based WebUI panel to assist with device management.".into();
            }
        }
        Lang::Ja => {
            out.profile.role = "POCO X3 Pro カスタムカーネル開発者".into();
            out.profile.availability = "カスタムカーネル開発に注力中".into();
            out.profile.hero_headline = "POCO X3 Pro 向けカスタムカーネルと KernelSU WebUI の開発。".into();
            out.profile.hero_summary = "スラバヤを拠点に、POCO X3 Pro のカスタムカーネル構築・検証と、KernelSU を使った端末管理用 WebUI を開発しています。".into();
            out.profile.bio_paragraphs = vec![
                "スラバヤで活動している Dalu Raziq Hidayatullah です。現在は POCO X3 Pro 用カスタムカーネルの保守と検証を中心に進めています。".into(),
                "カーネル作業に加えて、普段使う端末設定をわかりやすく扱える KernelSU ベースの WebUI パネルも作っています。".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "カスタムカーネル開発".into();
                p.summary = "POCO X3 Pro (vayu) 向け、Android 16・SuSFS v2.4.0 対応の 4.19.404-g30426637 カスタムカーネル開発と実機検証。".into();
                p.problem = "POCO X3 Pro の日常利用に合わせてカーネル設定や挙動を調整する必要がありました。".into();
                p.approach = "ビルド環境を整え、設定変更を段階的に適用したうえで、boot イメージのバックアップを取りつつ実機で確認しています。".into();
                p.outcome = "現在も保守中です。BakaSU 画面では 4.19.404-g30426637（Android 16、SuSFS v2.4.0、SELinux Enforcing）の稼働を確認できます。コードとリリースは GitHub にあります。".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "KernelSU ベース WebUI コントロール".into();
                p.year = c.active_label.into(); p.role = "WebUI・システム連携開発".into();
                p.summary = "KernelSU 上で POCO X3 Pro (vayu) を一か所から管理する E404 Kernel R8 WebUI パネル。".into();
                p.problem = "同じシェルコマンドを毎回手入力するのは手間がかかり、打ち間違いも起きやすくなります。".into();
                p.approach = "システム確認・ログ出力・更新・再読み込みのボタン、ホーム／ネットワーク／電源／画面／ベンチ／更新タブ、CPU と Adreno 640 のリアルタイム監視を備えています。".into();
                p.outcome = "root 状態、SELinux Enforcing、温度、稼働時間をまとめて確認しながら管理できます。コードとリリースは GitHub にあります。".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Android カスタムカーネル".into(); cap.description = "POCO X3 Pro 向けカーネルの設定、コンパイル、ソース管理、起動検証。".into(); }
                    "02" => { cap.area = "KernelSU 連携".into(); cap.description = "UI 操作とシステムコマンドを分離し、扱いやすい管理手順を整理。".into(); }
                    "03" => { cap.area = "端末管理 WebUI".into(); cap.description = "設定が見つけやすく、変更結果がすぐ分かる軽量な Web パネルを作成。".into(); }
                    "04" => { cap.area = "検証と保守".into(); cap.description = "書き込み前の boot バックアップ、設定差分の記録、テスト結果の整理。".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "POCO X3 Pro カスタムカーネルのビルドと安全な検証手順".into();
                n.date = c.active_label.into();
                n.summary = "ビルドしたカーネルを検証機へ書き込む前後の基本的な進め方。".into();
                n.content = vec![
                    "設定やパッチの変更は少しずつ試すことで、起動不良や不安定な箇所を切り分けやすくなります。".into(),
                    "新しいビルドを焼く前に元の boot イメージを必ず保存し、失敗時にすぐ戻せる状態にしておきます。".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "KernelSU ベース WebUI コントロールの設計メモ".into();
                n.date = c.active_label.into();
                n.summary = "画面側とシステム側スクリプトを分けて管理をシンプルにするためのメモ。".into();
                n.content = vec![
                    "よく使う設定を WebUI にまとめておくことで、長いシェルコマンドを打つ手間を減らせます。".into(),
                    "入力値の検証と実行結果のステータス表示があると、誤設定を防ぎつつ原因調査もしやすくなります。".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "POCO X3 Pro カスタムカーネル開発者".into(); e.organization = "個人プロジェクト".into();
                e.summary = "POCO X3 Pro 用カスタムカーネルの構成、ビルド、テストを担当。".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "WebUI コントロール (KernelSU) 開発".into(); e.organization = "個人プロジェクト".into();
                e.summary = "端末管理を補助する KernelSU ベースの WebUI を開発。".into();
            }
        }
        Lang::Zh => {
            out.profile.role = "POCO X3 Pro 第三方内核开发者".into();
            out.profile.availability = "专注于第三方内核开发".into();
            out.profile.hero_headline = "开发 POCO X3 Pro 第三方内核与基于 KernelSU 的 WebUI 面板。".into();
            out.profile.hero_summary = "我来自泗水，目前主要负责 POCO X3 Pro 第三方内核的编译测试，以及基于 KernelSU 的设备管理 WebUI。".into();
            out.profile.bio_paragraphs = vec![
                "我是 Dalu Raziq Hidayatullah，来自印尼泗水。目前主要精力放在维护和测试 POCO X3 Pro 的第三方内核。".into(),
                "除此之外，我也在开发基于 KernelSU 的 WebUI 面板，让日常设备设置更方便集中管理。".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "第三方内核开发".into();
                p.summary = "面向 POCO X3 Pro (vayu) 的 4.19.404-g30426637 内核配置、编译与实机测试，适配 Android 16 与 SuSFS v2.4.0。".into();
                p.problem = "需要根据 POCO X3 Pro 的日常使用需求调整内核配置与行为。".into();
                p.approach = "搭建编译工具链，分阶段应用配置改动，并在保留原厂 boot 镜像备份的前提下进行真机测试。".into();
                p.outcome = "持续维护中。BakaSU 截图显示 4.19.404-g30426637 在 Android 16、SuSFS v2.4.0 和 SELinux Enforcing 下运行。源码和发布包在 GitHub。".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "基于 KernelSU 的 WebUI 控制面板".into();
                p.year = c.active_label.into(); p.role = "WebUI 与系统集成开发".into();
                p.summary = "运行在 KernelSU 上的 E404 Kernel R8 网页控制面板，便于集中管理 POCO X3 Pro (vayu)。".into();
                p.problem = "反复输入相同的 shell 命令既繁琐，也容易输错参数。".into();
                p.approach = "提供系统检查、导出日志、更新与刷新快捷操作，包含主页、网络、电源、显示、跑分、更新标签页以及 CPU 和 Adreno 640 监控。".into();
                p.outcome = "可直观查看 root 状态、SELinux Enforcing、温度与运行时间。代码与发布页见 GitHub 仓库。".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Android 第三方内核".into(); cap.description = "POCO X3 Pro 内核配置、编译、源码维护和启动测试。".into(); }
                    "02" => { cap.area = "KernelSU 集成".into(); cap.description = "把界面操作和系统命令拆分清楚，让设备管理流程更规范。".into(); }
                    "03" => { cap.area = "设备控制 WebUI".into(); cap.description = "搭建轻量的网页控制面板，状态反馈直观明了。".into(); }
                    "04" => { cap.area = "测试与维护".into(); cap.description = "刷入前备份 boot 镜像，记录配置变动并整理测试结果。".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "POCO X3 Pro 第三方内核编译与安全测试流程".into();
                n.date = c.active_label.into();
                n.summary = "将编译好的内核刷入测试机前后的基础步骤。".into();
                n.content = vec![
                    "每次配置或补丁改动都分批测试，这样更容易定位启动或稳定性问题。".into(),
                    "刷入新版本前先备份原厂 boot 镜像，测试失败时能及时恢复设备。".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "设计基于 KernelSU 的 WebUI 控制面板".into();
                n.date = c.active_label.into();
                n.summary = "把网页控制层与系统脚本分离的一些经验记录。".into();
                n.content = vec![
                    "WebUI 把常用开关放在一起，省去反复敲长命令的麻烦。".into(),
                    "加上参数校验和执行状态反馈，可以减少误配置并方便排查报错。".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "POCO X3 Pro 第三方内核开发者".into(); e.organization = "个人项目".into();
                e.summary = "负责 POCO X3 Pro 第三方内核的配置、编译与测试。".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "WebUI Control (KernelSU) 开发者".into(); e.organization = "个人项目".into();
                e.summary = "开发用于辅助设备管理的 KernelSU WebUI 界面。".into();
            }
        }
        Lang::Ko => {
            out.profile.role = "POCO X3 Pro 커스텀 커널 개발자".into();
            out.profile.availability = "커스텀 커널 개발에 집중 중".into();
            out.profile.hero_headline = "POCO X3 Pro 커스텀 커널과 KernelSU 기반 WebUI 패널을 만듭니다.".into();
            out.profile.hero_summary = "수라바야에서 POCO X3 Pro 커스텀 커널 빌드와 테스트, 그리고 기기 관리를 돕는 KernelSU WebUI를 개발하고 있습니다.".into();
            out.profile.bio_paragraphs = vec![
                "수라바야에서 활동하는 Dalu Raziq Hidayatullah입니다. 지금은 POCO X3 Pro용 커스텀 커널을 관리하고 테스트하는 데 집중하고 있습니다.".into(),
                "커널 작업과 함께 기기 설정을 한곳에서 편하게 다룰 수 있는 KernelSU 기반 WebUI 패널도 개발하고 있습니다.".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "커스텀 커널 개발".into();
                p.summary = "Android 16 및 SuSFS v2.4.0 환경의 POCO X3 Pro (vayu)용 4.19.404-g30426637 커스텀 커널 개발과 테스트.".into();
                p.problem = "일상적인 POCO X3 Pro 사용 환경에 맞춰 커널 설정과 동작을 조정할 필요가 있었습니다.".into();
                p.approach = "빌드 툴체인을 구성하고 변경 사항을 단계별로 적용한 뒤, boot 이미지 백업을 유지하며 기기에서 테스트합니다.".into();
                p.outcome = "꾸준히 유지보수 중입니다. BakaSU 화면에서 4.19.404-g30426637(Android 16, SuSFS v2.4.0, SELinux Enforcing) 동작을 확인할 수 있습니다.".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "KernelSU 기반 WebUI 컨트롤".into();
                p.year = c.active_label.into(); p.role = "WebUI 및 시스템 연동 개발".into();
                p.summary = "KernelSU 위에서 POCO X3 Pro (vayu) 설정을 한곳에서 관리하는 E404 Kernel R8 WebUI 패널.".into();
                p.problem = "반복적인 셸 명령 입력은 번거롭고 오타 위험이 큽니다.".into();
                p.approach = "시스템 점검, 로그 내보내기, 업데이트, 새로고침 버튼과 홈/네트워크/전원/화면/벤치/업데이트 탭, CPU 및 Adreno 640 실시간 모니터링을 담았습니다.".into();
                p.outcome = "루트 상태, SELinux Enforcing, 온도, 가동 시간을 한눈에 확인할 수 있으며 코드와 릴리스는 GitHub 저장소에 있습니다.".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Android 커스텀 커널".into(); cap.description = "POCO X3 Pro 커널 구성, 컴파일, 소스 관리, 부팅 테스트.".into(); }
                    "02" => { cap.area = "KernelSU 연동".into(); cap.description = "UI 제어와 시스템 명령을 분리해 관리 흐름을 깔끔하게 유지.".into(); }
                    "03" => { cap.area = "기기 제어 WebUI".into(); cap.description = "설정에 쉽게 접근하고 변경 상태를 바로 확인할 수 있는 가벼운 웹 패널 제작.".into(); }
                    "04" => { cap.area = "테스트 및 유지보수".into(); cap.description = "플래싱 전 boot 이미지 백업, 변경 이력 기록, 테스트 결과 문서화.".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "POCO X3 Pro 커스텀 커널 빌드와 안전한 테스트 절차".into();
                n.date = c.active_label.into();
                n.summary = "컴파일한 커널을 테스트 기기에 플래싱하기 전후의 기본 절차.".into();
                n.content = vec![
                    "설정이나 패치 변경은 단계별로 테스트해야 부팅 문제나 안정성 원인을 찾기 쉽습니다.".into(),
                    "새 빌드를 올리기 전에 순정 boot 이미지를 백업해 두면 실패 시 빠르게 복구할 수 있습니다.".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "KernelSU 기반 제어 WebUI 설계 메모".into();
                n.date = c.active_label.into();
                n.summary = "웹 제어 화면과 시스템 스크립트를 분리해 관리하는 방법에 대한 짧은 기록.".into();
                n.content = vec![
                    "자주 바꾸는 옵션을 WebUI에 모아 두면 긴 셸 명령을 반복 입력하지 않아도 됩니다.".into(),
                    "입력 검증과 실행 상태 메시지가 있으면 설정 실수를 줄이고 문제 추적이 쉬워집니다.".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "POCO X3 Pro 커스텀 커널 개발자".into(); e.organization = "개인 프로젝트".into();
                e.summary = "POCO X3 Pro 커스텀 커널 구성, 컴파일, 테스트 담당.".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "WebUI Control (KernelSU) 개발자".into(); e.organization = "개인 프로젝트".into();
                e.summary = "기기 관리를 돕는 KernelSU 기반 WebUI 패널 제작.".into();
            }
        }
        Lang::Ru => {
            out.profile.role = "Разработчик кастомного ядра POCO X3 Pro".into();
            out.profile.availability = "Сосредоточен на разработке ядра".into();
            out.profile.hero_headline = "Разрабатываю кастомное ядро для POCO X3 Pro и WebUI на базе KernelSU.".into();
            out.profile.hero_summary = "Я разработчик из Сурабаи. Занимаюсь сборкой и тестированием кастомного ядра для POCO X3 Pro, а также веб-панелью управления на базе KernelSU.".into();
            out.profile.bio_paragraphs = vec![
                "Меня зовут Dalu Raziq Hidayatullah, я из Сурабаи. Сейчас основное внимание уделяю поддержке и тестированию кастомного ядра для POCO X3 Pro.".into(),
                "Параллельно делаю WebUI на базе KernelSU, чтобы настраивать устройство через понятный веб-интерфейс.".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "Разработка кастомного ядра".into();
                p.summary = "Разработка, сборка и тестирование кастомного ядра 4.19.404-g30426637 для POCO X3 Pro (vayu) на Android 16 с SuSFS v2.4.0.".into();
                p.problem = "Нужно было адаптировать конфигурацию и поведение ядра под повседневное использование POCO X3 Pro.".into();
                p.approach = "Настройка сборочного окружения, пошаговые изменения конфигурации и проверка каждой сборки на устройстве с резервной копией boot image.".into();
                p.outcome = "Проект поддерживается. Скриншот BakaSU подтверждает работу 4.19.404-g30426637 на Android 16 с SuSFS v2.4.0 и SELinux Enforcing. Код и релизы на GitHub.".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "WebUI Control на базе KernelSU".into();
                p.year = c.active_label.into(); p.role = "WebUI и системная интеграция".into();
                p.summary = "Веб-панель E404 Kernel R8 поверх KernelSU для управления POCO X3 Pro (vayu) в одном месте.".into();
                p.problem = "Постоянно вводить одинаковые shell-команды неудобно и легко ошибиться.".into();
                p.approach = "Быстрые действия (проверка системы, экспорт лога, обновление, перезагрузка), вкладки главной, сети, питания, экрана, тестов и обновлений, а также мониторинг CPU и Adreno 640.".into();
                p.outcome = "Отображает статус root, SELinux Enforcing, температуры и аптайм. Код и релизы размещены на GitHub.".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Кастомное ядро Android".into(); cap.description = "Настройка, компиляция, ведение исходников и проверка загрузки на POCO X3 Pro.".into(); }
                    "02" => { cap.area = "Интеграция KernelSU".into(); cap.description = "Четкое разделение интерфейса и системных команд для удобного управления устройством.".into(); }
                    "03" => { cap.area = "WebUI для устройства".into(); cap.description = "Легкие веб-панели, где настройки под рукой, а статус изменений виден сразу.".into(); }
                    "04" => { cap.area = "Тестирование и поддержка".into(); cap.description = "Резервная копия boot image перед прошивкой, учет правок конфигурации и фиксация результатов тестов.".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "Сборка и безопасное тестирование ядра POCO X3 Pro".into();
                n.date = c.active_label.into();
                n.summary = "Базовые шаги до и после прошивки собранного ядра на тестовое устройство.".into();
                n.content = vec![
                    "Каждая правка конфигурации или патч проверяются по отдельности, чтобы проще находить причины сбоев.".into(),
                    "Перед прошивкой новой сборки обязательно сохраняется копия штатного boot image для быстрого отката.".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "Устройство WebUI-панели на базе KernelSU".into();
                n.date = c.active_label.into();
                n.summary = "Короткие заметки об отделении веб-интерфейса от системных скриптов.".into();
                n.content = vec![
                    "WebUI собирает частые параметры в одном окне, чтобы не вводить длинные команды вручную.".into(),
                    "Проверка ввода и понятный вывод статуса помогают избежать ошибок настройки и быстрее искать сбои.".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "Разработчик кастомного ядра POCO X3 Pro".into(); e.organization = "Личный проект".into();
                e.summary = "Настройка, компиляция и проверка кастомного ядра для POCO X3 Pro.".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "Разработчик WebUI Control (KernelSU)".into(); e.organization = "Личный проект".into();
                e.summary = "Создание веб-интерфейса на базе KernelSU для управления устройством.".into();
            }
        }
        Lang::Es => {
            out.profile.role = "Desarrollador de kernel personalizado POCO X3 Pro".into();
            out.profile.availability = "Enfocado en el kernel personalizado".into();
            out.profile.hero_headline = "Desarrollo de kernel personalizado para POCO X3 Pro y panel WebUI con KernelSU.".into();
            out.profile.hero_summary = "Soy desarrollador de Surabaya. Me dedico a compilar y probar el kernel de POCO X3 Pro, junto con una interfaz WebUI basada en KernelSU.".into();
            out.profile.bio_paragraphs = vec![
                "Soy Dalu Raziq Hidayatullah, de Surabaya. Ahora mismo me centro en mantener y probar un kernel personalizado para el POCO X3 Pro.".into(),
                "Además del kernel, construyo un panel WebUI basado en KernelSU para facilitar el ajuste del dispositivo desde un solo sitio.".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "Desarrollador de kernel".into();
                p.summary = "Desarrollo, compilación y pruebas diarias del kernel 4.19.404-g30426637 para POCO X3 Pro (vayu) en Android 16 con SuSFS v2.4.0.".into();
                p.problem = "Ajustar la configuración y el comportamiento del kernel al uso diario del POCO X3 Pro.".into();
                p.approach = "Preparar el entorno de compilación, aplicar cambios gradualmente y probar cada build en el equipo con respaldo de boot image.".into();
                p.outcome = "En mantenimiento activo. La captura de BakaSU muestra 4.19.404-g30426637 en Android 16 con SuSFS v2.4.0 y SELinux Enforcing. Código y lanzamientos en GitHub.".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "WebUI Control basado en KernelSU".into();
                p.year = c.active_label.into(); p.role = "WebUI e integración de sistema".into();
                p.summary = "Panel web E404 Kernel R8 sobre KernelSU para gestionar un POCO X3 Pro (vayu) desde un único lugar.".into();
                p.problem = "Repetir comandos de shell con frecuencia resulta incómodo y propenso a errores.".into();
                p.approach = "Incluye acciones rápidas (revisión del sistema, exportar registro, actualización, recarga), pestañas de inicio, red, energía, pantalla, bench y update, además de monitor de CPU y Adreno 640.".into();
                p.outcome = "Muestra estado root, SELinux Enforcing, temperaturas y uptime directamente. Código y lanzamientos en GitHub.".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Kernel personalizado Android".into(); cap.description = "Configuración, compilación, mantenimiento del código y pruebas de arranque en POCO X3 Pro.".into(); }
                    "02" => { cap.area = "Integración KernelSU".into(); cap.description = "Separación clara entre los controles de usuario y los comandos del sistema.".into(); }
                    "03" => { cap.area = "WebUI de control".into(); cap.description = "Paneles web ligeros con ajustes accesibles y estados fáciles de leer.".into(); }
                    "04" => { cap.area = "Pruebas y mantenimiento".into(); cap.description = "Respaldo de boot image antes de flashear, registro de cambios y documentación de pruebas.".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "Compilación y prueba segura del kernel POCO X3 Pro".into();
                n.date = c.active_label.into();
                n.summary = "Pasos básicos antes y después de flashear un kernel compilado en el equipo de prueba.".into();
                n.content = vec![
                    "Cada cambio o parche se prueba por etapas para localizar antes cualquier problema de arranque o estabilidad.".into(),
                    "Siempre se guarda una copia del boot image original antes de probar una nueva build.".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "Diseño de una WebUI basada en KernelSU".into();
                n.date = c.active_label.into();
                n.summary = "Apuntes breves sobre separar la interfaz web de los scripts del sistema.".into();
                n.content = vec![
                    "La WebUI agrupa los ajustes frecuentes para evitar escribir comandos largos en cada ocasión.".into(),
                    "Validar entradas y mostrar el estado de ejecución ayuda a prevenir errores de configuración.".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "Desarrollador de kernel POCO X3 Pro".into(); e.organization = "Proyecto independiente".into();
                e.summary = "Configuración, compilación y pruebas del kernel personalizado para POCO X3 Pro.".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "Desarrollador WebUI Control (KernelSU)".into(); e.organization = "Proyecto independiente".into();
                e.summary = "Desarrollo de una interfaz WebUI basada en KernelSU para gestión del dispositivo.".into();
            }
        }
        Lang::Pt => {
            out.profile.role = "Desenvolvedor de kernel custom POCO X3 Pro".into();
            out.profile.availability = "Focado em kernel custom".into();
            out.profile.hero_headline = "Desenvolvimento de kernel custom para POCO X3 Pro e painel WebUI com KernelSU.".into();
            out.profile.hero_summary = "Sou desenvolvedor de Surabaya, focado em compilar e testar o kernel do POCO X3 Pro e em criar um painel WebUI baseado em KernelSU.".into();
            out.profile.bio_paragraphs = vec![
                "Sou Dalu Raziq Hidayatullah, de Surabaya. Atualmente concentro meu tempo em manter e testar um kernel custom para o POCO X3 Pro.".into(),
                "Além do kernel, também desenvolvo uma interface WebUI baseada em KernelSU para facilitar o gerenciamento do aparelho.".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "Desenvolvedor de kernel".into();
                p.summary = "Desenvolvimento, compilação e testes diários do kernel 4.19.404-g30426637 para POCO X3 Pro (vayu) no Android 16 com SuSFS v2.4.0.".into();
                p.problem = "Ajustar configuração e comportamento do kernel para o uso diário no POCO X3 Pro.".into();
                p.approach = "Configurar o toolchain, aplicar mudanças em etapas e testar cada build no aparelho com backup da boot image.".into();
                p.outcome = "Em manutenção ativa. A captura do BakaSU mostra 4.19.404-g30426637 no Android 16 com SuSFS v2.4.0 e SELinux Enforcing. Código e versões no GitHub.".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "WebUI Control baseado em KernelSU".into();
                p.year = c.active_label.into(); p.role = "WebUI e integração de sistema".into();
                p.summary = "Painel web E404 Kernel R8 sobre KernelSU para organizar o POCO X3 Pro (vayu) em um só lugar.".into();
                p.problem = "Executar os mesmos comandos no shell repetidamente é pouco prático e sujeito a erros.".into();
                p.approach = "Traz ações rápidas (checagem do sistema, exportar log, atualizar, recarregar), abas de início, rede, energia, tela, bench e update, e monitoramento de CPU e Adreno 640.".into();
                p.outcome = "Mostra status root, SELinux Enforcing, temperaturas e uptime em tempo real. Código e versões no GitHub.".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Kernel custom Android".into(); cap.description = "Configuração, compilação, cuidado com o código-fonte e testes de boot no POCO X3 Pro.".into(); }
                    "02" => { cap.area = "Integração KernelSU".into(); cap.description = "Separação clara entre os controles da interface e os comandos do sistema.".into(); }
                    "03" => { cap.area = "WebUI de controle".into(); cap.description = "Painéis web leves com ajustes acessíveis e status fácil de acompanhar.".into(); }
                    "04" => { cap.area = "Testes e manutenção".into(); cap.description = "Backup da boot image antes do flash, registro de alterações e documentação dos testes.".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "Build e teste seguro do kernel POCO X3 Pro".into();
                n.date = c.active_label.into();
                n.summary = "Etapas básicas antes e depois de gravar o kernel compilado no aparelho de teste.".into();
                n.content = vec![
                    "Cada alteração ou patch é testado aos poucos para facilitar o diagnóstico de falhas.".into(),
                    "Um backup da boot image original é mantido antes de testar qualquer nova build.".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "Projeto de WebUI de controle com KernelSU".into();
                n.date = c.active_label.into();
                n.summary = "Notas rápidas sobre separar a camada web dos scripts do sistema.".into();
                n.content = vec![
                    "A WebUI reúne opções usadas com frequência para evitar digitar comandos longos toda vez.".into(),
                    "Validação de entrada e mensagens de status claras ajudam a evitar configurações incorretas.".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "Desenvolvedor de kernel POCO X3 Pro".into(); e.organization = "Projeto independente".into();
                e.summary = "Configuração, compilação e testes do kernel custom para POCO X3 Pro.".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "Desenvolvedor WebUI Control (KernelSU)".into(); e.organization = "Projeto independente".into();
                e.summary = "Criação de painel WebUI baseado em KernelSU para gerenciar o dispositivo.".into();
            }
        }
        Lang::De => {
            out.profile.role = "POCO X3 Pro Custom-Kernel-Entwickler".into();
            out.profile.availability = "Fokus auf Custom-Kernel-Entwicklung".into();
            out.profile.hero_headline = "Custom-Kernel für das POCO X3 Pro und ein KernelSU-WebUI-Panel.".into();
            out.profile.hero_summary = "Ich entwickle in Surabaya Builds und Tests für einen POCO X3 Pro Custom-Kernel sowie ein WebUI auf Basis von KernelSU.".into();
            out.profile.bio_paragraphs = vec![
                "Ich bin Dalu Raziq Hidayatullah aus Surabaya. Aktuell liegt mein Schwerpunkt auf der Pflege und dem Testen eines Custom-Kernels für das POCO X3 Pro.".into(),
                "Zusätzlich baue ich ein WebUI auf KernelSU-Basis, damit Geräteeinstellungen übersichtlich an einem Ort bedient werden können.".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "Custom-Kernel-Entwickler".into();
                p.summary = "Entwicklung, Build und Tests des Kernels 4.19.404-g30426637 für das POCO X3 Pro (vayu) unter Android 16 mit SuSFS v2.4.0.".into();
                p.problem = "Kernel-Konfiguration und Verhalten sollten an den Alltag auf dem POCO X3 Pro angepasst werden.".into();
                p.approach = "Build-Toolchain einrichten, Änderungen schrittweise testen und dabei stets ein Backup des Boot-Images bereithalten.".into();
                p.outcome = "Laufend gepflegt. Der BakaSU-Screenshot zeigt 4.19.404-g30426637 unter Android 16 mit SuSFS v2.4.0 und SELinux Enforcing. Code und Releases liegen auf GitHub.".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "KernelSU WebUI Control".into();
                p.year = c.active_label.into(); p.role = "WebUI- & Systemintegration".into();
                p.summary = "E404-Kernel-R8-Weboberfläche auf KernelSU-Basis zur Verwaltung des POCO X3 Pro (vayu) an einem Ort.".into();
                p.problem = "Wiederkehrende Shell-Befehle sind umständlich und anfällig für Tippfehler.".into();
                p.approach = "Schnellaktionen (Systemprüfung, Log-Export, Update, Neu laden), Tabs für Start, Netzwerk, Energie, Display, Bench und Update sowie CPU- und Adreno-640-Anzeige.".into();
                p.outcome = "Zeigt Root-Status, SELinux Enforcing, Temperaturen und Uptime direkt an. Code und Releases stehen auf GitHub.".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Android Custom-Kernel".into(); cap.description = "Konfiguration, Kompilierung, Quellenpflege und Boot-Tests auf dem POCO X3 Pro.".into(); }
                    "02" => { cap.area = "KernelSU-Integration".into(); cap.description = "Klare Trennung zwischen Bedienoberfläche und Systembefehlen.".into(); }
                    "03" => { cap.area = "Geräte-WebUI".into(); cap.description = "Schlanke Weboberflächen mit gut erreichbaren Einstellungen und klarem Status.".into(); }
                    "04" => { cap.area = "Tests & Wartung".into(); cap.description = "Boot-Image-Backups vor dem Flashen, Änderungsprotokolle und dokumentierte Tests.".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "Build und sicheres Testen eines POCO X3 Pro Kernels".into();
                n.date = c.active_label.into();
                n.summary = "Grundlegende Schritte vor und nach dem Flashen eines neuen Builds.".into();
                n.content = vec![
                    "Jede Änderung wird schrittweise geprüft, damit Fehler beim Start leichter einzugrenzen sind.".into(),
                    "Vor jedem neuen Build bleibt ein Backup des Original-Boot-Images griffbereit.".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "Aufbau einer KernelSU-WebUI".into();
                n.date = c.active_label.into();
                n.summary = "Kurze Notizen zur Trennung von Weboberfläche und Systemskripten.".into();
                n.content = vec![
                    "Oft genutzte Optionen liegen gebündelt in der WebUI statt in langen Shell-Befehlen.".into(),
                    "Eingabeprüfung und Statusausgaben reduzieren Fehlkonfigurationen.".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "POCO X3 Pro Custom-Kernel-Entwickler".into(); e.organization = "Eigenständiges Projekt".into();
                e.summary = "Konfiguration, Kompilierung und Testen des Custom-Kernels für das POCO X3 Pro.".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "WebUI Control (KernelSU) Entwickler".into(); e.organization = "Eigenständiges Projekt".into();
                e.summary = "Entwicklung einer KernelSU-WebUI zur Geräteverwaltung.".into();
            }
        }
        Lang::Fr => {
            out.profile.role = "Développeur kernel personnalisé POCO X3 Pro".into();
            out.profile.availability = "Concentré sur le kernel personnalisé".into();
            out.profile.hero_headline = "Développement d'un kernel personnalisé POCO X3 Pro et d'un WebUI KernelSU.".into();
            out.profile.hero_summary = "Basé à Surabaya, je compile et teste le kernel du POCO X3 Pro tout en développant un panneau WebUI basé sur KernelSU.".into();
            out.profile.bio_paragraphs = vec![
                "Je suis Dalu Raziq Hidayatullah, basé à Surabaya. Je me consacre actuellement à la maintenance et aux tests d'un kernel personnalisé pour le POCO X3 Pro.".into(),
                "En parallèle, je conçois un panneau WebUI basé sur KernelSU afin de regrouper et simplifier les réglages du téléphone.".into(),
            ];
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "custom-kernel-poco-x3-pro") {
                p.year = c.active_label.into(); p.role = "Développeur kernel".into();
                p.summary = "Développement, compilation et tests quotidiens du kernel 4.19.404-g30426637 pour POCO X3 Pro (vayu) sous Android 16 avec SuSFS v2.4.0.".into();
                p.problem = "Adapter la configuration et le comportement du kernel à un usage quotidien sur POCO X3 Pro.".into();
                p.approach = "Préparer la chaîne de compilation, appliquer les changements par étapes et tester chaque build avec une sauvegarde du boot image.".into();
                p.outcome = "Maintenu activement. La capture BakaSU montre 4.19.404-g30426637 sous Android 16 avec SuSFS v2.4.0 et SELinux Enforcing. Code et versions sur GitHub.".into();
            }
            if let Some(p) = out.projects.iter_mut().find(|p| p.id == "webui-control-ksu") {
                p.title = "WebUI Control basé sur KernelSU".into();
                p.year = c.active_label.into(); p.role = "WebUI et intégration système".into();
                p.summary = "Panneau web E404 Kernel R8 au-dessus de KernelSU pour gérer le POCO X3 Pro (vayu) au même endroit.".into();
                p.problem = "Saisir les mêmes commandes shell à répétition est fastidieux et source d'erreurs.".into();
                p.approach = "Actions rapides (vérification système, export des journaux, mise à jour, rechargement), onglets accueil, réseau, énergie, écran, bench et update, ainsi que le suivi CPU et Adreno 640.".into();
                p.outcome = "Affiche directement l'état root, SELinux Enforcing, les températures et l'uptime. Code et versions sur GitHub.".into();
            }
            for cap in out.capabilities.iter_mut() {
                match cap.index.as_str() {
                    "01" => { cap.area = "Kernel personnalisé Android".into(); cap.description = "Configuration, compilation, suivi des sources et tests de démarrage sur POCO X3 Pro.".into(); }
                    "02" => { cap.area = "Intégration KernelSU".into(); cap.description = "Séparation nette entre l'interface de contrôle et les commandes système.".into(); }
                    "03" => { cap.area = "WebUI de contrôle".into(); cap.description = "Panneaux web légers avec réglages accessibles et statuts lisibles.".into(); }
                    "04" => { cap.area = "Tests et maintenance".into(); cap.description = "Sauvegarde du boot image avant flash, suivi des modifications et documentation des essais.".into(); }
                    _ => {}
                }
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "alur-uji-custom-kernel") {
                n.title = "Compilation et tests sûrs du kernel POCO X3 Pro".into();
                n.date = c.active_label.into();
                n.summary = "Étapes de base avant et après le flash d'un kernel compilé sur l'appareil de test.".into();
                n.content = vec![
                    "Chaque changement ou correctif est testé progressivement pour mieux isoler les problèmes de démarrage.".into(),
                    "Une sauvegarde du boot image d'origine est toujours conservée avant de flasher une nouvelle build.".into(),
                ];
            }
            if let Some(n) = out.notes.iter_mut().find(|n| n.id == "desain-webui-ksu") {
                n.title = "Concevoir une WebUI de contrôle KernelSU".into();
                n.date = c.active_label.into();
                n.summary = "Notes courtes sur la séparation entre l'interface web et les scripts système.".into();
                n.content = vec![
                    "La WebUI rassemble les réglages courants afin d'éviter les longues commandes shell.".into(),
                    "La validation des entrées et les statuts clairs limitent les erreurs de configuration.".into(),
                ];
            }
            if let Some(e) = out.experience.get_mut(0) {
                e.period = c.active_label.into(); e.role = "Développeur kernel POCO X3 Pro".into(); e.organization = "Projet indépendant".into();
                e.summary = "Configuration, compilation et tests du kernel personnalisé pour POCO X3 Pro.".into();
            }
            if let Some(e) = out.experience.get_mut(1) {
                e.period = c.active_label.into(); e.role = "Développeur WebUI Control (KernelSU)".into(); e.organization = "Projet indépendant".into();
                e.summary = "Conception d'un panneau WebUI basé sur KernelSU pour la gestion de l'appareil.".into();
            }
        }
    }

    out
}
