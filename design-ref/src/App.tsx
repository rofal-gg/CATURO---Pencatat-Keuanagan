import { useEffect, useRef, useState } from "react";
import {
  BottomSheet,
  Button,
  Card,
  Chip,
  EmptyState,
  ListRow,
  Segmented,
  Switch,
} from "./components/ui";

type IconName =
  | "home"
  | "sparkles"
  | "mic"
  | "chart"
  | "flame"
  | "sync"
  | "card"
  | "bell"
  | "settings"
  | "wallet"
  | "user"
  | "automation"
  | "palette"
  | "shield"
  | "sliders"
  | "chevron"
  | "inbox"
  | "clock"
  | "eye"
  | "eyeOff"
  | "plus"
  | "piggy"
  | "transfer"
  | "repeat"
  | "file"
  | "send"
  | "star"
  | "receipt"
  | "camera"
  | "image";

function Icon({ name, size = 24 }: { name: IconName; size?: number }) {
  const paths: Record<IconName, React.ReactNode> = {
    home: (
      <>
        <path d="m3 11 9-8 9 8" />
        <path d="M5 10v10h14V10M9 20v-6h6v6" />
      </>
    ),
    sparkles: (
      <>
        <path d="m12 3 1.2 3.8L17 8l-3.8 1.2L12 13l-1.2-3.8L7 8l3.8-1.2L12 3Z" />
        <path d="m19 14 .7 2.3L22 17l-2.3.7L19 20l-.7-2.3L16 17l2.3-.7L19 14ZM5 14l.8 2.2L8 17l-2.2.8L5 20l-.8-2.2L2 17l2.2-.8L5 14Z" />
      </>
    ),
    mic: (
      <>
        <rect height="12" rx="4" width="8" x="8" y="2" />
        <path d="M5 11a7 7 0 0 0 14 0M12 18v4M8 22h8" />
      </>
    ),
    chart: (
      <>
        <path d="M4 20V10M10 20V4M16 20v-7M22 20H2" />
      </>
    ),
    flame: <path d="M12 22c4.4 0 7-3 7-7.1 0-3-1.7-5.8-5.2-8.9.1 2.4-1 4.1-2.3 5-1-3.6-3.1-5.8-3.1-5.8C6.2 7.8 5 10.4 5 13.2 5 18.4 8.1 22 12 22Z" />,
    sync: (
      <>
        <path d="M20 7h-5V2" />
        <path d="M20 7a8 8 0 0 0-14-2M4 17h5v5M4 17a8 8 0 0 0 14 2" />
      </>
    ),
    card: (
      <>
        <rect height="15" rx="2.5" width="20" x="2" y="4.5" />
        <path d="M2 9h20M6 15h4" />
      </>
    ),
    bell: (
      <>
        <path d="M18 9a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9Z" />
        <path d="M10 22h4" />
      </>
    ),
    settings: (
      <>
        <circle cx="12" cy="12" r="3" />
        <path d="M19.4 15a2 2 0 0 0 .4 2.2l.1.1-2.6 2.6-.1-.1a2 2 0 0 0-2.2-.4 2 2 0 0 0-1.2 1.8V22h-3.6v-.8A2 2 0 0 0 9 19.4a2 2 0 0 0-2.2.4l-.1.1-2.6-2.6.1-.1A2 2 0 0 0 4.6 15a2 2 0 0 0-1.8-1.2H2v-3.6h.8A2 2 0 0 0 4.6 9a2 2 0 0 0-.4-2.2l-.1-.1 2.6-2.6.1.1A2 2 0 0 0 9 4.6a2 2 0 0 0 1.2-1.8V2h3.6v.8A2 2 0 0 0 15 4.6a2 2 0 0 0 2.2-.4l.1-.1 2.6 2.6-.1.1a2 2 0 0 0-.4 2.2 2 2 0 0 0 1.8 1.2h.8v3.6h-.8A2 2 0 0 0 19.4 15Z" />
      </>
    ),
    wallet: (
      <>
        <path d="M3 6.5A2.5 2.5 0 0 1 5.5 4H19v16H5.5A2.5 2.5 0 0 1 3 17.5v-11Z" />
        <path d="M15 10h6v5h-6a2.5 2.5 0 0 1 0-5Z" />
      </>
    ),
    user: (
      <>
        <circle cx="12" cy="8" r="4" />
        <path d="M4 21a8 8 0 0 1 16 0" />
      </>
    ),
    automation: (
      <>
        <path d="M4 7h16M7 4v6M4 17h16M17 14v6" />
      </>
    ),
    palette: (
      <>
        <path d="M12 3a9 9 0 0 0 0 18h1.5a2 2 0 0 0 0-4H12a2 2 0 0 1 0-4h3a6 6 0 0 0 0-12h-3Z" />
        <path d="M7.5 10h.01M9 6.5h.01M14 6h.01" />
      </>
    ),
    shield: <path d="M12 22s8-4 8-11V5l-8-3-8 3v6c0 7 8 11 8 11ZM9 12l2 2 4-5" />,
    sliders: (
      <>
        <path d="M4 6h4M12 6h8M4 18h8M16 18h4" />
        <circle cx="10" cy="6" r="2" />
        <circle cx="14" cy="18" r="2" />
      </>
    ),
    chevron: <path d="m9 18 6-6-6-6" />,
    inbox: (
      <>
        <path d="M4 4h16v16H4z" />
        <path d="M4 14h4l2 3h4l2-3h4" />
      </>
    ),
    clock: (
      <>
        <circle cx="12" cy="12" r="9" />
        <path d="M12 7v5l3 2" />
      </>
    ),
    eye: (
      <>
        <path d="M2.5 12s3.5-6 9.5-6 9.5 6 9.5 6-3.5 6-9.5 6-9.5-6-9.5-6Z" />
        <circle cx="12" cy="12" r="2.5" />
      </>
    ),
    eyeOff: (
      <>
        <path d="m3 3 18 18M10.6 6.2A8 8 0 0 1 12 6c6 0 9.5 6 9.5 6a15 15 0 0 1-2 2.7M6.2 6.2C3.8 7.8 2.5 12 2.5 12s3.5 6 9.5 6a8 8 0 0 0 2-.2" />
      </>
    ),
    plus: <path d="M12 5v14M5 12h14" />,
    piggy: (
      <>
        <path d="M5 11a7 7 0 0 1 12.8-3.8L22 8v5l-2.3.8A7 7 0 0 1 16 17v3h-3v-2H9v2H6v-3.1A6 6 0 0 1 5 11Z" />
        <path d="M8 8 6 4c2.5-.3 4.2.7 5 2M17 10h.01" />
      </>
    ),
    transfer: (
      <>
        <path d="M4 7h15M16 4l3 3-3 3M20 17H5M8 14l-3 3 3 3" />
      </>
    ),
    repeat: (
      <>
        <path d="M20 7h-5V2M20 7a8 8 0 0 0-14-2M4 17h5v5M4 17a8 8 0 0 0 14 2" />
      </>
    ),
    file: (
      <>
        <path d="M6 2h8l4 4v16H6zM14 2v5h4" />
        <path d="M8.5 15h7M8.5 18h5" />
      </>
    ),
    send: <path d="m22 2-7 20-4-9-9-4 20-7ZM11 13l5-5" />,
    star: <path d="m12 2 3 6.2 6.8 1-4.9 4.8 1.2 6.8-6.1-3.2-6.1 3.2 1.2-6.8-4.9-4.8 6.8-1L12 2Z" />,
    receipt: (
      <>
        <path d="M6 3v18l3-2 3 2 3-2 3 2V3l-3 2-3-2-3 2-3-2Z" />
        <path d="M9 10h6M9 14h4" />
      </>
    ),
    camera: (
      <>
        <path d="M4 7h3l2-3h6l2 3h3v13H4z" />
        <circle cx="12" cy="13" r="4" />
      </>
    ),
    image: (
      <>
        <rect height="16" rx="2" width="20" x="2" y="4" />
        <circle cx="8" cy="9" r="2" />
        <path d="m4 18 5-5 3 3 2-2 6 4" />
      </>
    ),
  };

  return (
    <svg
      aria-hidden="true"
      fill="none"
      height={size}
      stroke="currentColor"
      strokeLinecap="round"
      strokeLinejoin="round"
      strokeWidth="2"
      viewBox="0 0 24 24"
      width={size}
    >
      {paths[name]}
    </svg>
  );
}

const tabs = [
  { id: "Beranda", icon: "home" as IconName },
  { id: "Asisten", icon: "sparkles" as IconName },
  { id: "Laporan", icon: "chart" as IconName },
  { id: "Realita", icon: "flame" as IconName },
];

export type CaturoTransaction = {
  id: number;
  name: string;
  amount: number;
  category: string;
  icon: IconName;
  time: string;
};

const seedTransactions: CaturoTransaction[] = [
  { id: 1, name: "Jual nasi bungkus", amount: 15000, category: "Penjualan", icon: "chart", time: "Hari ini · 09:12" },
  { id: 2, name: "Kulakan bahan", amount: -480000, category: "Belanja", icon: "card", time: "Hari ini · 07:40" },
  { id: 3, name: "Token listrik", amount: -50000, category: "Utilitas", icon: "file", time: "Kemarin · 19:05" },
];

function formatRupiah(value: number) {
  return `Rp ${Math.abs(value).toLocaleString("id-ID")}`;
}

const screenCopy: Record<string, { title: string; description: string; tone: string }> = {
  Beranda: {
    title: "Beranda siap ditata",
    description: "Ringkasan saldo, dompet, anggaran, tabungan, dan transaksi akan hadir di tahap berikutnya.",
    tone: "Mulai dari sini",
  },
  Asisten: {
    title: "Asisten caturo",
    description: "Ruang percakapan untuk membantu pencatatan dan memahami keuangan usahamu.",
    tone: "Tanya apa saja",
  },
  Laporan: {
    title: "Laporan yang mudah dibaca",
    description: "Lihat perkembangan pemasukan, pengeluaran, dan arus kas dalam satu tempat.",
    tone: "Kerangka laporan",
  },
  Realita: {
    title: "Cek realita usahamu",
    description: "Insight sederhana untuk membantu melihat kondisi usaha dengan lebih jernih.",
    tone: "Insight usaha",
  },
};

type SettingItem = {
  title: string;
  subtitle: string;
  icon: IconName;
  kind?: "toggle" | "danger" | "pro" | "status";
  toggleKey?: string;
  status?: string;
  action?: "logout";
};

type SettingGroup = {
  id: string;
  title: string;
  icon: IconName;
  subtitle: string;
  items: SettingItem[];
};

const settingGroups: SettingGroup[] = [
  {
    id: "account",
    title: "Akun & Profil",
    icon: "user",
    subtitle: "Profil, akun, sinkronisasi, dan paket Pro",
    items: [
      {
        title: "Sinkronisasi Awan",
        subtitle: "arl829701@gmail.com",
        icon: "user",
        kind: "status",
        status: "Terhubung",
      },
      {
        title: "Edit Profil",
        subtitle: "Nama Profil: percobaan • Tipe Akun: Pribadi",
        icon: "user",
      },
      {
        title: "Sinkronisasi Manual",
        subtitle: "Paksa simpan data ke awan sekarang",
        icon: "sync",
      },
      {
        title: "Upgrade ke caturo Pro",
        subtitle: "Mulai dari Rp12.500/bulan (Hemat s.d. 57%)",
        icon: "star",
        kind: "pro",
        status: "Pro",
      },
      {
        title: "Keluar / Sign Out",
        subtitle: "Hapus sesi login dari HP ini",
        icon: "send",
        kind: "danger",
        action: "logout",
      },
      {
        title: "Hapus akun caturo",
        subtitle: "Hapus akun dan seluruh data secara permanen",
        icon: "receipt",
        kind: "danger",
      },
    ],
  },
  {
    id: "finance",
    title: "Pengelolaan Keuangan",
    icon: "wallet",
    subtitle: "Dompet, kategori, anggaran, dan tabungan",
    items: [
      {
        title: "Kelola Kategori",
        subtitle: "Tambah, edit, atau hapus kategori transaksi",
        icon: "sliders",
      },
      {
        title: "Kelola Dompet",
        subtitle: "Atur dompet dan pembagian uang Anda",
        icon: "wallet",
      },
      {
        title: "Kelola Anggaran",
        subtitle: "Buat dan pantau batas pengeluaran Anda",
        icon: "chart",
      },
      {
        title: "Target Tabungan",
        subtitle: "Rencanakan dan pantau target menabung bersama",
        icon: "piggy",
      },
      {
        title: "Transaksi Rutin",
        subtitle: "Gaji, cicilan, sewa, tagihan — dicatat sesuai jadwal",
        icon: "repeat",
      },
      {
        title: "Impor dari CSV",
        subtitle: "Pindahkan catatan dari aplikasi lain atau mutasi bank",
        icon: "file",
      },
      {
        title: "Sesuaikan Saldo",
        subtitle: "Saldo: Rp ••••••",
        icon: "wallet",
      },
    ],
  },
  {
    id: "automation",
    title: "Otomatisasi",
    icon: "automation",
    subtitle: "Impor otomatis, notifikasi, dan koneksi",
    items: [
      {
        title: "Aktifkan auto-import dari notifikasi",
        subtitle: "caturo baca notifikasi bank/e-wallet untuk buat draf transaksi otomatis",
        icon: "bell",
        kind: "toggle",
        toggleKey: "autoImport",
      },
      {
        title: "Tampilkan notifikasi balasan saat transaksi terdeteksi",
        subtitle: "caturo akan munculkan notifikasi singkat dengan tombol Simpan",
        icon: "inbox",
        kind: "toggle",
        toggleKey: "replyNotification",
      },
      {
        title: "Hubungkan Bot Telegram",
        subtitle: "Catat transaksi dengan mengirim chat atau foto struk ke bot",
        icon: "send",
      },
      {
        title: "Hubungkan ke Web (PC)",
        subtitle: "Buka dashboard & laporan di PC",
        icon: "card",
      },
    ],
  },
  {
    id: "display",
    title: "Tampilan & Format",
    icon: "palette",
    subtitle: "Mata uang, tema, widget, dan urutan",
    items: [
      {
        title: "Mata Uang",
        subtitle: "Rupiah (IDR)",
        icon: "wallet",
        kind: "status",
        status: "IDR",
      },
      {
        title: "Tema",
        subtitle: "Terang",
        icon: "palette",
        kind: "status",
        status: "Terang",
      },
      {
        title: "Urutan Tampilan Beranda",
        subtitle: "Saldo, dompet, anggaran, target, lalu transaksi",
        icon: "sliders",
      },
      {
        title: "Mode Ringkasan Widget (4x2)",
        subtitle: "Arus Kas Hari Ini • Saldo Kas & Dompet",
        icon: "chart",
      },
      {
        title: "Pasang Widget ke Homescreen",
        subtitle: "Tambah pintasan & info kas hari ini ke layar utama",
        icon: "home",
      },
    ],
  },
  {
    id: "security",
    title: "Keamanan & Privasi",
    icon: "shield",
    subtitle: "PIN, izin aplikasi, dan kontrol data",
    items: [
      {
        title: "Buat PIN Keamanan",
        subtitle: "Lindungi data Anda dengan kunci PIN",
        icon: "shield",
        kind: "status",
        status: "Belum diatur",
      },
      {
        title: "Sidik Jari / Wajah",
        subtitle: "Aktifkan PIN terlebih dahulu",
        icon: "user",
        kind: "toggle",
        toggleKey: "biometric",
      },
      {
        title: "Izin Aplikasi",
        subtitle: "Kelola notifikasi, kamera, dan penyimpanan",
        icon: "settings",
      },
      {
        title: "Kebijakan Privasi",
        subtitle: "Data Anda sepenuhnya milik Anda",
        icon: "shield",
      },
      {
        title: "Hapus Data Lokal",
        subtitle: "Hapus seluruh data yang tersimpan di perangkat ini",
        icon: "receipt",
        kind: "danger",
      },
    ],
  },
  {
    id: "advanced",
    title: "Tingkat Lanjut",
    icon: "sliders",
    subtitle: "Bantuan, info aplikasi, dan opsi tambahan",
    items: [
      {
        title: "Bantuan & Lapor Kendala",
        subtitle: "Hubungi kami di support@install-in.com",
        icon: "inbox",
      },
      {
        title: "Butuh Bantuan atau Lapor Kendala?",
        subtitle: "Kirim keluhan/masukan langsung ke support@install-in.com",
        icon: "inbox",
      },
      {
        title: "Kepo sama app kita yang lain?",
        subtitle: "Bosan yang itu-itu? Cek aplikasi lainnya.",
        icon: "sparkles",
      },
      {
        title: "Tentang caturo",
        subtitle: "Versi 1.0 • Informasi aplikasi",
        icon: "inbox",
      },
    ],
  },
];

type ManagementKind =
  | "wallets"
  | "categories"
  | "budgets"
  | "savings"
  | "recurring"
  | "csv"
  | "web"
  | "telegram"
  | "pro"
  | "pinSetup"
  | "pinUnlock"
  | "profile";

const expenseCategories = [
  "Belanja & Hiburan",
  "Lain-lain",
  "Makan & Minum",
  "Sosial & Amal",
  "Tagihan & Cicilan",
  "Transportasi",
];

const incomeCategories = ["Penjualan", "Gaji", "Bonus", "Investasi", "Lain-lain"];

const pickerIcons: IconName[] = ["wallet", "card", "piggy", "home", "file", "star"];
const pickerColors = ["#38A3A5", "#6C8EBF", "#FF9F68", "#F59E0B", "#EC4899", "#14B8A6"];

function ManagementHeader({
  title,
  onBack,
  action,
  onAction,
}: {
  title: string;
  onBack: () => void;
  action: string;
  onAction: () => void;
}) {
  return (
    <header className="management-header">
      <button aria-label="Kembali" onClick={onBack} type="button">
        ←
      </button>
      <div>
        <span>PENGELOLAAN KEUANGAN</span>
        <h2>{title}</h2>
      </div>
      <button className="management-header__action" onClick={onAction} type="button">
        {action}
      </button>
    </header>
  );
}

function FormField({
  label,
  value,
  onChange,
  inputMode,
}: {
  label: string;
  value: string;
  onChange: (value: string) => void;
  inputMode?: "text" | "numeric";
}) {
  return (
    <label className="management-field">
      <span>{label}</span>
      <input inputMode={inputMode} onChange={(event) => onChange(event.target.value)} value={value} />
    </label>
  );
}

function IconColorPicker({
  icon,
  color,
  onIconChange,
  onColorChange,
}: {
  icon: IconName;
  color: string;
  onIconChange: (value: IconName) => void;
  onColorChange: (value: string) => void;
}) {
  return (
    <>
      <fieldset className="management-picker">
        <legend>Pilih Ikon</legend>
        <div className="icon-picker">
          {pickerIcons.map((item) => (
            <button
              aria-label={`Pilih ikon ${item}`}
              className={item === icon ? "is-selected" : ""}
              key={item}
              onClick={() => onIconChange(item)}
              type="button"
            >
              <Icon name={item} size={22} />
            </button>
          ))}
        </div>
      </fieldset>
      <fieldset className="management-picker">
        <legend>Pilih Warna Aksen</legend>
        <div className="color-picker">
          {pickerColors.map((item) => (
            <button
              aria-label={`Pilih warna ${item}`}
              className={item === color ? "is-selected" : ""}
              key={item}
              onClick={() => onColorChange(item)}
              style={{ backgroundColor: item }}
              type="button"
            />
          ))}
        </div>
      </fieldset>
    </>
  );
}

function SheetActions({ onCancel, submitLabel = "Simpan" }: { onCancel: () => void; submitLabel?: string }) {
  return (
    <div className="management-sheet-actions">
      <Button onClick={onCancel} variant="secondary">
        Batal
      </Button>
      <Button onClick={onCancel}>{submitLabel}</Button>
    </div>
  );
}

function WalletsScreen({ onBack }: { onBack: () => void }) {
  const [dialog, setDialog] = useState<"add" | "edit" | "delete" | "reorder" | "transfer" | null>(null);
  const [name, setName] = useState("Dompet Utama");
  const [balance, setBalance] = useState("0");
  const [icon, setIcon] = useState<IconName>("wallet");
  const [color, setColor] = useState("#38A3A5");

  const openAdd = () => {
    setName("");
    setBalance("0");
    setIcon("wallet");
    setColor("#38A3A5");
    setDialog("add");
  };

  const openEdit = () => {
    setName("Dompet Utama");
    setBalance("0");
    setIcon("wallet");
    setColor("#38A3A5");
    setDialog("edit");
  };

  return (
    <section className="management-screen">
      <ManagementHeader
        action="Atur urutan"
        onAction={() => setDialog("reorder")}
        onBack={onBack}
        title="Kelola Dompet"
      />
      <div className="management-content">
        <div className="management-tools">
          <p>Dompet menyimpan saldo dan membantu memisahkan uang sesuai kebutuhan.</p>
          <Button onClick={() => setDialog("transfer")} variant="secondary">
            <Icon name="transfer" size={18} />
            Transfer Antar Dompet
          </Button>
        </div>
        <Card className="management-list">
          <ListRow
            icon={
              <span style={{ color }}>
                <Icon name={icon} size={23} />
              </span>
            }
            subtitle="Rp ••••••"
            title="Dompet Utama"
            trailing={
              <span className="management-row-actions">
                <Chip tone="teal">Utama</Chip>
                <button aria-label="Edit Dompet Utama" onClick={openEdit} type="button">
                  Edit
                </button>
                <button aria-label="Hapus Dompet Utama" onClick={() => setDialog("delete")} type="button">
                  Hapus
                </button>
              </span>
            }
          />
        </Card>
      </div>
      <button aria-label="Tambah Dompet" className="management-fab" onClick={openAdd} type="button">
        <Icon name="plus" size={28} />
      </button>

      <BottomSheet
        eyebrow="DOMPET"
        onClose={() => setDialog(null)}
        open={dialog === "add" || dialog === "edit"}
        title={dialog === "edit" ? "Edit Dompet" : "Tambah Dompet"}
      >
        <div className="management-form">
          <FormField label="Nama Dompet" onChange={setName} value={name} />
          <FormField
            inputMode="numeric"
            label={dialog === "edit" ? "Saldo Saat Ini (Rp)" : "Total Uang di Dompet (Rp)"}
            onChange={setBalance}
            value={balance}
          />
          <IconColorPicker
            color={color}
            icon={icon}
            onColorChange={setColor}
            onIconChange={setIcon}
          />
          <SheetActions onCancel={() => setDialog(null)} />
        </div>
      </BottomSheet>

      <BottomSheet
        eyebrow="KONFIRMASI"
        onClose={() => setDialog(null)}
        open={dialog === "delete"}
        title="Hapus Dompet?"
      >
        <p className="confirm-copy">
          Dompet Utama akan dihapus. Pastikan saldo dan transaksi sudah dipindahkan terlebih dahulu.
        </p>
        <SheetActions onCancel={() => setDialog(null)} submitLabel="Hapus" />
      </BottomSheet>

      <BottomSheet
        eyebrow="URUTAN"
        onClose={() => setDialog(null)}
        open={dialog === "reorder"}
        title="Urutan Dompet"
      >
        <p className="management-sheet-copy">Pindahkan dengan panah. Urutan berlaku di perangkat ini.</p>
        <Card className="reorder-list">
          <div className="reorder-row">
            <strong>Dompet Utama</strong>
            <div>
              <button aria-label="Naikkan Dompet Utama" disabled type="button">
                ↑
                <span className="sr-only">Naikkan Dompet Utama</span>
              </button>
              <button aria-label="Turunkan Dompet Utama" disabled type="button">
                ↓
                <span className="sr-only">Turunkan Dompet Utama</span>
              </button>
            </div>
          </div>
        </Card>
        <SheetActions onCancel={() => setDialog(null)} />
      </BottomSheet>

      <BottomSheet
        eyebrow="TRANSFER"
        onClose={() => setDialog(null)}
        open={dialog === "transfer"}
        title="Transfer Antar Dompet"
      >
        <div className="management-form">
          <FormField label="Dompet Asal" onChange={() => undefined} value="Dompet Utama" />
          <FormField label="Dompet Tujuan" onChange={() => undefined} value="Pilih dompet tujuan" />
          <FormField inputMode="numeric" label="Jumlah Transfer (Rp)" onChange={() => undefined} value="0" />
          <SheetActions onCancel={() => setDialog(null)} submitLabel="Transfer" />
        </div>
      </BottomSheet>
    </section>
  );
}

function CategoriesScreen({ onBack }: { onBack: () => void }) {
  const [tab, setTab] = useState("Pengeluaran");
  const [expenseItems, setExpenseItems] = useState(expenseCategories);
  const [incomeItems, setIncomeItems] = useState(incomeCategories);
  const [dialog, setDialog] = useState<"add" | "edit" | "delete" | "reorder" | null>(null);
  const [selected, setSelected] = useState("");
  const [name, setName] = useState("");
  const [icon, setIcon] = useState<IconName>("sliders");
  const [color, setColor] = useState("#FF9F68");
  const items = tab === "Pengeluaran" ? expenseItems : incomeItems;

  const setItems = (next: string[]) =>
    tab === "Pengeluaran" ? setExpenseItems(next) : setIncomeItems(next);

  const moveItem = (index: number, direction: -1 | 1) => {
    const nextIndex = index + direction;
    if (nextIndex < 0 || nextIndex >= items.length) return;
    const next = [...items];
    [next[index], next[nextIndex]] = [next[nextIndex], next[index]];
    setItems(next);
  };

  const openEdit = (item: string) => {
    setSelected(item);
    setName(item);
    setDialog("edit");
  };

  return (
    <section className="management-screen">
      <ManagementHeader
        action="Atur urutan"
        onAction={() => setDialog("reorder")}
        onBack={onBack}
        title="Kelola Kategori"
      />
      <div className="category-tabs">
        <Segmented onChange={setTab} options={["Pengeluaran", "Pemasukan"]} value={tab} />
      </div>
      <div className="management-content category-content">
        <Card className="management-list category-list">
          {items.map((item, index) => (
            <ListRow
              icon={
                <Icon
                  name={
                    tab === "Pemasukan"
                      ? index % 2
                        ? "wallet"
                        : "chart"
                      : (["card", "sliders", "file", "user", "repeat", "transfer"][index] as IconName)
                  }
                  size={22}
                />
              }
              key={item}
              subtitle="Kategori bawaan"
              title={item}
              trailing={
                <span className="management-row-actions category-actions">
                  <button aria-label={`Edit ${item}`} onClick={() => openEdit(item)} type="button">
                    Edit
                  </button>
                  <button
                    aria-label={`Hapus ${item}`}
                    onClick={() => {
                      setSelected(item);
                      setDialog("delete");
                    }}
                    type="button"
                  >
                    Hapus
                  </button>
                </span>
              }
            />
          ))}
        </Card>
      </div>
      <button
        aria-label="Tambah Kategori"
        className="management-fab"
        onClick={() => {
          setName("");
          setSelected("");
          setDialog("add");
        }}
        type="button"
      >
        <Icon name="plus" size={28} />
      </button>

      <BottomSheet
        eyebrow={tab.toUpperCase()}
        onClose={() => setDialog(null)}
        open={dialog === "add" || dialog === "edit"}
        title={dialog === "edit" ? "Edit Kategori" : "Tambah Kategori"}
      >
        <div className="management-form">
          <FormField label="Nama Kategori" onChange={setName} value={name} />
          <IconColorPicker
            color={color}
            icon={icon}
            onColorChange={setColor}
            onIconChange={setIcon}
          />
          <SheetActions onCancel={() => setDialog(null)} />
        </div>
      </BottomSheet>

      <BottomSheet
        eyebrow="KONFIRMASI"
        onClose={() => setDialog(null)}
        open={dialog === "delete"}
        title="Hapus Kategori?"
      >
        <p className="confirm-copy">
          Kategori “{selected}” akan dihapus. Transaksi yang sudah tercatat tidak ikut terhapus.
        </p>
        <SheetActions onCancel={() => setDialog(null)} submitLabel="Hapus" />
      </BottomSheet>

      <BottomSheet
        eyebrow={tab.toUpperCase()}
        onClose={() => setDialog(null)}
        open={dialog === "reorder"}
        title="Urutan Kategori"
      >
        <p className="management-sheet-copy">Pindahkan dengan panah. Urutan berlaku di perangkat ini.</p>
        <Card className="reorder-list">
          {items.map((item, index) => (
            <div className="reorder-row" key={item}>
              <strong>{item}</strong>
              <div>
                <button
                  aria-label={`Naikkan ${item}`}
                  disabled={index === 0}
                  onClick={() => moveItem(index, -1)}
                  type="button"
                >
                  ↑<span className="sr-only">Naikkan {item}</span>
                </button>
                <button
                  aria-label={`Turunkan ${item}`}
                  disabled={index === items.length - 1}
                  onClick={() => moveItem(index, 1)}
                  type="button"
                >
                  ↓<span className="sr-only">Turunkan {item}</span>
                </button>
              </div>
            </div>
          ))}
        </Card>
        <SheetActions onCancel={() => setDialog(null)} />
      </BottomSheet>
    </section>
  );
}

function BudgetsScreen({ onBack }: { onBack: () => void }) {
  const [dialogOpen, setDialogOpen] = useState(false);
  const [scope, setScope] = useState("Pilih Kategori");
  const [budgetName, setBudgetName] = useState("");
  const [selectedCategories, setSelectedCategories] = useState<string[]>([]);
  const [amount, setAmount] = useState("");
  const [period, setPeriod] = useState("Bulanan");

  const periods = ["Harian", "Mingguan", "Bulanan", "Tahunan", "Kustom"];

  const toggleCategory = (category: string) => {
    setSelectedCategories((current) =>
      current.includes(category) ? current.filter((item) => item !== category) : [...current, category],
    );
  };

  const toggleAll = () => {
    setSelectedCategories((current) =>
      current.length === expenseCategories.length ? [] : [...expenseCategories],
    );
  };

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>PENGELOLAAN KEUANGAN</span>
          <h2>Kelola Anggaran</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="management-empty-card">
          <EmptyState
            action={
              <Button onClick={() => setDialogOpen(true)}>
                <Icon name="plus" size={18} />
                Buat Anggaran
              </Button>
            }
            description="Belum ada anggaran aktif. Buat anggaran untuk kontrol pengeluaran."
            icon={<Icon name="chart" size={28} />}
            title="Belum Ada Anggaran"
          />
        </Card>
      </div>

      <button
        aria-label="Tambah Anggaran"
        className="management-fab"
        onClick={() => setDialogOpen(true)}
        type="button"
      >
        <Icon name="plus" size={28} />
      </button>

      <BottomSheet
        eyebrow="ANGGARAN"
        onClose={() => setDialogOpen(false)}
        open={dialogOpen}
        title="Tambah Anggaran"
      >
        <div className="management-form">
          <Segmented onChange={setScope} options={["Pilih Kategori", "Semua Kategori"]} value={scope} />
          <FormField label="Nama Anggaran (Opsional)" onChange={setBudgetName} value={budgetName} />

          {scope === "Pilih Kategori" && (
            <div className="budget-category-section">
              <div className="budget-category-header">
                <span>Pilih Kategori ({selectedCategories.length} dipilih)</span>
                <button onClick={toggleAll} type="button">
                  {selectedCategories.length === expenseCategories.length ? "Hapus Semua" : "Pilih Semua"}
                </button>
              </div>
              <div className="budget-category-grid">
                {expenseCategories.map((category, index) => {
                  const active = selectedCategories.includes(category);
                  const iconName = (["card", "sliders", "file", "user", "repeat", "transfer"][
                    index
                  ] ?? "sliders") as IconName;
                  return (
                    <button
                      className={`budget-category-tile ${active ? "is-selected" : ""}`}
                      key={category}
                      onClick={() => toggleCategory(category)}
                      type="button"
                    >
                      <span>
                        <Icon name={iconName} size={20} />
                      </span>
                      <small>{category}</small>
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          <div className="form-section-label">Target Anggaran</div>
          <FormField
            inputMode="numeric"
            label="Jumlah Anggaran"
            onChange={setAmount}
            value={amount}
          />

          <div className="form-section-label">Periode Anggaran</div>
          <div className="pill-row" role="radiogroup" aria-label="Periode Anggaran">
            {periods.map((item) => (
              <button
                aria-checked={period === item}
                className={`pill-option ${period === item ? "is-selected" : ""}`}
                key={item}
                onClick={() => setPeriod(item)}
                role="radio"
                type="button"
              >
                {item}
              </button>
            ))}
          </div>

          <SheetActions onCancel={() => setDialogOpen(false)} />
        </div>
      </BottomSheet>
    </section>
  );
}

function SavingsScreen({ onBack }: { onBack: () => void }) {
  const [tab, setTab] = useState("Semua (0)");
  const [dialogOpen, setDialogOpen] = useState(false);
  const [targetName, setTargetName] = useState("");
  const [nominal, setNominal] = useState("");
  const [initialDeposit, setInitialDeposit] = useState("0");
  const [targetDate, setTargetDate] = useState("2026-12-31");
  const [color, setColor] = useState("#38A3A5");
  const [note, setNote] = useState("");

  const quickAmounts = [
    { label: "1 Juta", value: "1000000" },
    { label: "5 Juta", value: "5000000" },
    { label: "10 Juta", value: "10000000" },
    { label: "25 Juta", value: "25000000" },
    { label: "50 Juta", value: "50000000" },
  ];

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>PENGELOLAAN KEUANGAN</span>
          <h2>Target Tabungan</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="savings-hero-card">
          <div className="savings-hero-top">
            <span>Total Tabungan Terkumpul</span>
            <Chip tone="neutral">0 Target Aktif</Chip>
          </div>
          <strong className="savings-hero-amount">Rp ••••••</strong>
          <p>Disimpan aman &amp; tersinkron multi-device</p>
        </Card>

        <div className="savings-tabs" role="tablist" aria-label="Filter Target Tabungan">
          {["Semua (0)", "Aktif (0)", "Selesai (0)"].map((item) => (
            <button
              aria-selected={tab === item}
              className={`pill-option ${tab === item ? "is-selected" : ""}`}
              key={item}
              onClick={() => setTab(item)}
              role="tab"
              type="button"
            >
              {item}
            </button>
          ))}
        </div>

        <Card className="management-empty-card">
          <EmptyState
            action={
              <Button onClick={() => setDialogOpen(true)}>
                <Icon name="plus" size={18} />
                Buat Target Pertama
              </Button>
            }
            description="Mulai impian finansial Anda dengan membuat target menabung bersama."
            icon={<Icon name="piggy" size={28} />}
            title="Belum Ada Target Tabungan"
          />
        </Card>
      </div>

      <button
        aria-label="Tambah Target Tabungan"
        className="management-fab"
        onClick={() => setDialogOpen(true)}
        type="button"
      >
        <Icon name="plus" size={28} />
      </button>

      <BottomSheet
        eyebrow="TARGET TABUNGAN"
        onClose={() => setDialogOpen(false)}
        open={dialogOpen}
        title="Buat Target Tabungan"
      >
        <div className="management-form">
          <FormField label="Nama Target" onChange={setTargetName} value={targetName} />
          <FormField
            inputMode="numeric"
            label="Target Nominal (Rp)"
            onChange={setNominal}
            value={nominal}
          />

          <div className="quick-amount-row">
            {quickAmounts.map((item) => (
              <button
                className={`pill-option ${nominal === item.value ? "is-selected" : ""}`}
                key={item.label}
                onClick={() => setNominal(item.value)}
                type="button"
              >
                {item.label}
              </button>
            ))}
          </div>

          <FormField
            inputMode="numeric"
            label="Setoran Awal (Rp)"
            onChange={setInitialDeposit}
            value={initialDeposit}
          />

          <label className="management-field">
            <span>Target Tanggal</span>
            <input
              onChange={(event) => setTargetDate(event.target.value)}
              type="date"
              value={targetDate}
            />
          </label>

          <fieldset className="management-picker">
            <legend>Pilih Warna Aksen</legend>
            <div className="color-picker">
              {pickerColors.map((item) => (
                <button
                  aria-label={`Pilih warna ${item}`}
                  className={item === color ? "is-selected" : ""}
                  key={item}
                  onClick={() => setColor(item)}
                  style={{ backgroundColor: item }}
                  type="button"
                />
              ))}
            </div>
          </fieldset>

          <FormField label="Catatan (Opsional)" onChange={setNote} value={note} />
          <SheetActions onCancel={() => setDialogOpen(false)} />
        </div>
      </BottomSheet>
    </section>
  );
}

function RecurringScreen({ onBack }: { onBack: () => void }) {
  const [dialogOpen, setDialogOpen] = useState(false);
  const [txType, setTxType] = useState("Pengeluaran");
  const [nominal, setNominal] = useState("");
  const [category, setCategory] = useState("Pilih kategori");
  const [wallet, setWallet] = useState("Tanpa dompet");
  const [note, setNote] = useState("");
  const [intervalCount, setIntervalCount] = useState("1");
  const [intervalUnit, setIntervalUnit] = useState("Bulan");
  const [startDate, setStartDate] = useState("2026-12-12");
  const [noEndDate, setNoEndDate] = useState(true);
  const [dueMode, setDueMode] = useState<"remind" | "auto">("remind");

  const formattedStart = new Date(`${startDate}T00:00:00`).toLocaleDateString("id-ID", {
    day: "numeric",
    month: "short",
    year: "numeric",
  });
  const dayNumber = new Date(`${startDate}T00:00:00`).getDate() || 12;

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>PENGELOLAAN KEUANGAN</span>
          <h2>Transaksi Rutin</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="management-empty-card">
          <EmptyState
            action={
              <Button onClick={() => setDialogOpen(true)}>
                <Icon name="plus" size={18} />
                Buat Transaksi Rutin
              </Button>
            }
            description="Gaji, cicilan, sewa, tagihan — dicatat sesuai jadwal."
            icon={<Icon name="repeat" size={28} />}
            title="Belum Ada Transaksi Rutin"
          />
        </Card>
      </div>

      <button
        aria-label="Transaksi rutin baru"
        className="management-fab"
        onClick={() => setDialogOpen(true)}
        type="button"
      >
        <Icon name="plus" size={28} />
      </button>

      <BottomSheet
        eyebrow="TRANSAKSI RUTIN"
        onClose={() => setDialogOpen(false)}
        open={dialogOpen}
        title="Transaksi rutin baru"
      >
        <div className="management-form">
          <Segmented onChange={setTxType} options={["Pengeluaran", "Pemasukan"]} value={txType} />
          <FormField inputMode="numeric" label="Nominal" onChange={setNominal} value={nominal} />

          <label className="management-field">
            <span>Kategori</span>
            <select onChange={(event) => setCategory(event.target.value)} value={category}>
              <option value="Pilih kategori">Pilih kategori</option>
              {(txType === "Pengeluaran" ? expenseCategories : incomeCategories).map((item) => (
                <option key={item} value={item}>
                  {item}
                </option>
              ))}
            </select>
          </label>

          <label className="management-field">
            <span>Dompet (opsional)</span>
            <select onChange={(event) => setWallet(event.target.value)} value={wallet}>
              <option value="Tanpa dompet">Tanpa dompet</option>
              <option value="Dompet Utama">Dompet Utama</option>
            </select>
          </label>

          <FormField
            label="Catatan (mis. Gaji, Sewa kos)"
            onChange={setNote}
            value={note}
          />

          <div className="form-section-label">Ulangi</div>
          <div className="repeat-interval-row">
            <span>Setiap</span>
            <input
              inputMode="numeric"
              onChange={(event) => setIntervalCount(event.target.value)}
              value={intervalCount}
            />
          </div>

          <div className="pill-row">
            {["Hari", "Minggu", "Bulan", "Tahun"].map((unit) => (
              <button
                className={`pill-option ${intervalUnit === unit ? "is-selected" : ""}`}
                key={unit}
                onClick={() => setIntervalUnit(unit)}
                type="button"
              >
                {unit}
              </button>
            ))}
          </div>

          <label className="management-field">
            <span>Mulai: {formattedStart}</span>
            <input
              onChange={(event) => setStartDate(event.target.value)}
              type="date"
              value={startDate}
            />
          </label>
          <p className="management-sheet-copy">
            Setiap {intervalUnit.toLowerCase()}, tgl {dayNumber}
          </p>

          <button
            className={`date-toggle-row ${noEndDate ? "is-selected" : ""}`}
            onClick={() => setNoEndDate(!noEndDate)}
            type="button"
          >
            <span>Tanpa tanggal berakhir</span>
            <Chip tone={noEndDate ? "teal" : "neutral"}>{noEndDate ? "Aktif" : "Atur"}</Chip>
          </button>

          <div className="form-section-label">Saat jatuh tempo</div>
          <div className="due-mode-list" role="radiogroup" aria-label="Saat jatuh tempo">
            <button
              aria-checked={dueMode === "remind"}
              className={`due-mode-card ${dueMode === "remind" ? "is-selected" : ""}`}
              onClick={() => setDueMode("remind")}
              role="radio"
              type="button"
            >
              <span className="due-mode-radio" />
              <div>
                <strong>Ingatkan dulu</strong>
                <small>
                  Kamu dapat notifikasi, lalu catat dengan sekali tap. Cocok untuk tagihan yang
                  nominalnya berubah.
                </small>
              </div>
            </button>
            <button
              aria-checked={dueMode === "auto"}
              className={`due-mode-card ${dueMode === "auto" ? "is-selected" : ""}`}
              onClick={() => setDueMode("auto")}
              role="radio"
              type="button"
            >
              <span className="due-mode-radio" />
              <div>
                <strong>Catat otomatis</strong>
                <small>
                  Transaksi langsung tercatat sesuai jadwal tanpa perlu konfirmasi.
                </small>
              </div>
            </button>
          </div>

          <SheetActions onCancel={() => setDialogOpen(false)} />
        </div>
      </BottomSheet>
    </section>
  );
}

function CsvImportScreen({ onBack }: { onBack: () => void }) {
  const [pickedMock, setPickedMock] = useState(false);

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>PENGELOLAAN KEUANGAN</span>
          <h2>Impor dari CSV</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="csv-card">
          <div className="csv-card__head">
            <span className="dashboard-icon">
              <Icon name="file" size={24} />
            </span>
            <div>
              <strong>Pindahkan catatan dari aplikasi lain atau mutasi bank</strong>
              <p>Impor transaksi secara massal ke caturo dengan format CSV.</p>
            </div>
          </div>

          <div className="csv-steps">
            <div className="csv-step">
              <span>1</span>
              <div>
                <strong>Siapkan file CSV</strong>
                <small>
                  Pastikan file memiliki kolom tanggal, nominal, jenis transaksi, kategori, dan
                  catatan.
                </small>
              </div>
            </div>
            <div className="csv-step">
              <span>2</span>
              <div>
                <strong>Cocokkan kolom otomatis</strong>
                <small>
                  caturo membaca format tanggal Indonesia dan angka Rupiah sebelum disimpan.
                </small>
              </div>
            </div>
            <div className="csv-step">
              <span>3</span>
              <div>
                <strong>Periksa sebelum impor</strong>
                <small>Kamu bisa meninjau ringkasan baris terlebih dahulu.</small>
              </div>
            </div>
          </div>

          <div className="csv-note">
            Maksimal 5.000 baris per file CSV untuk menjaga performa perangkat.
          </div>

          <Button onClick={() => setPickedMock(true)}>Pilih file CSV</Button>
          {pickedMock && (
            <p className="settings-mock-note">
              Prototipe UI — pemilihan file CSV hanya tampilan contoh dan tidak membaca perangkat.
            </p>
          )}
        </Card>
      </div>
    </section>
  );
}

function WebPairingScreen({ onBack }: { onBack: () => void }) {
  const [copied, setCopied] = useState(false);
  const [qrMock, setQrMock] = useState(false);

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>OTOMATISASI</span>
          <h2>Hubungkan ke Web</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="web-hero-card">
          <span className="web-hero-icon">
            <Icon name="card" size={28} />
          </span>
          <h3>Pantau Laporan di PC</h3>
          <p>
            Buka caturo.web.id di browser PC/Tablet Anda, lalu scan QR atau input kode untuk masuk.
          </p>
          <Button onClick={() => setQrMock(true)}>
            <Icon name="camera" size={18} />
            Scan QR Code
          </Button>
          {qrMock && (
            <p className="settings-mock-note">
              Prototipe UI — pemindai QR tidak mengakses kamera.
            </p>
          )}
        </Card>

        <Card className="web-code-card">
          <span className="web-code-label">Kode Undangan (untuk input di Web)</span>
          <div className="web-code-row">
            <strong>WARUNG-PHEH9K</strong>
            <Button onClick={() => setCopied(true)} variant="secondary">
              {copied ? "Kode disalin" : "Salin Kode"}
            </Button>
          </div>
          <p>
            Buka caturo.web.id di PC → pilih &ldquo;Input Kode Manual&rdquo; → ketik kode ini
          </p>
        </Card>

        <div className="web-access-section">
          <h3>Permintaan Akses</h3>
          <p>Jika Anda mengetik kode di web, permintaannya akan muncul di bawah ini.</p>
          <Card className="web-access-empty">
            <span>Tidak ada permintaan aktif</span>
          </Card>
        </div>
      </div>
    </section>
  );
}

function TelegramScreen({ onBack }: { onBack: () => void }) {
  const [linkedMock, setLinkedMock] = useState(false);

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>OTOMATISASI</span>
          <h2>Hubungkan Bot Telegram</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="csv-card">
          <div className="csv-card__head">
            <span className="dashboard-icon">
              <Icon name="send" size={23} />
            </span>
            <div>
              <strong>Catat transaksi dengan mengirim chat atau foto struk ke bot</strong>
              <p>Status: {linkedMock ? "Simulasi terhubung" : "Belum terhubung"}</p>
            </div>
          </div>

          <div className="csv-steps">
            <div className="csv-step">
              <span>1</span>
              <div>
                <strong>Buka bot caturo di Telegram</strong>
                <small>Kirim pesan teks seperti &ldquo;Beli kopi 18 ribu&rdquo; atau foto struk.</small>
              </div>
            </div>
            <div className="csv-step">
              <span>2</span>
              <div>
                <strong>Masukkan kode pairing</strong>
                <small>Gunakan kode sementara dari aplikasi untuk menautkan akun usahamu.</small>
              </div>
            </div>
          </div>

          <Button onClick={() => setLinkedMock(!linkedMock)}>
            {linkedMock ? "Putuskan Koneksi (Mockup)" : "Hubungkan Bot Telegram"}
          </Button>
          <p className="settings-mock-note">
            Prototipe UI — tidak terhubung ke bot Telegram, API, atau kredensial nyata.
          </p>
        </Card>
      </div>
    </section>
  );
}

function ProPaywallScreen({ onBack }: { onBack: () => void }) {
  const [plan, setPlan] = useState<"yearly" | "monthly">("yearly");
  const [mocked, setMocked] = useState(false);

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>AKUN &amp; PROFIL</span>
          <h2>Upgrade ke caturo Pro</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="pro-hero-card">
          <div className="pro-badge-row">
            <span className="pro-star-badge">
              <Icon name="star" size={16} />
              Pro
            </span>
            <Chip tone="orange">Hemat s.d. 57%</Chip>
          </div>
          <h3>Upgrade ke caturo Pro</h3>
          <p>Mulai dari Rp12.500/bulan (Hemat s.d. 57%)</p>
        </Card>

        <div className="pro-plan-grid">
          <button
            className={`pro-plan-card ${plan === "yearly" ? "is-selected" : ""}`}
            onClick={() => setPlan("yearly")}
            type="button"
          >
            <strong>Tahunan</strong>
            <span>Rp12.500/bulan</span>
            <small>Ditagih 1 tahun sekali</small>
          </button>
          <button
            className={`pro-plan-card ${plan === "monthly" ? "is-selected" : ""}`}
            onClick={() => setPlan("monthly")}
            type="button"
          >
            <strong>Bulanan</strong>
            <span>Rp29.000/bulan</span>
            <small>Fleksibel tiap bulan</small>
          </button>
        </div>

        <Card className="pro-ad-banner">
          <span className="dashboard-icon saving-card__icon">
            <Icon name="sparkles" size={20} />
          </span>
          <div>
            <strong>Banner Iklan (Mockup)</strong>
            <small>Pengguna gratis melihat banner sponsor; Pro bebas iklan dan batas scan.</small>
          </div>
        </Card>

        <Button onClick={() => setMocked(true)}>Aktifkan caturo Pro (Mockup)</Button>
        {mocked && (
          <p className="settings-mock-note">
            Prototipe UI — tidak ada pembayaran atau langganan nyata.
          </p>
        )}
      </div>
    </section>
  );
}

function PinScreen({
  mode,
  onBack,
  onSwitchMode,
}: {
  mode: "setup" | "unlock";
  onBack: () => void;
  onSwitchMode: () => void;
}) {
  const [digits, setDigits] = useState("");

  const pressDigit = (digit: string) => {
    if (digits.length >= 6) return;
    setDigits((current) => current + digit);
  };

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>KEAMANAN &amp; PRIVASI</span>
          <h2>{mode === "setup" ? "Buat PIN Keamanan" : "Kunci PIN caturo"}</h2>
        </div>
      </header>

      <div className="management-content pin-content">
        <Card className="pin-card">
          <span className="dashboard-icon">
            <Icon name="shield" size={26} />
          </span>
          <h3>{mode === "setup" ? "Buat 6 digit PIN baru" : "Masukkan PIN untuk membuka"}</h3>
          <p>Lindungi data Anda dengan kunci PIN</p>

          <div aria-label={`${digits.length} dari 6 digit terisi`} className="pin-dots">
            {[0, 1, 2, 3, 4, 5].map((index) => (
              <span className={index < digits.length ? "is-filled" : ""} key={index} />
            ))}
          </div>

          <div className="pin-keypad">
            {["1", "2", "3", "4", "5", "6", "7", "8", "9", "Hapus", "0", "OK"].map((key) => (
              <button
                key={key}
                onClick={() => {
                  if (key === "Hapus") setDigits((current) => current.slice(0, -1));
                  else if (key === "OK") onBack();
                  else pressDigit(key);
                }}
                type="button"
              >
                {key}
              </button>
            ))}
          </div>

          <Button onClick={onSwitchMode} variant="secondary">
            {mode === "setup" ? "Pratinjau Layar Buka PIN" : "Kembali ke Buat PIN"}
          </Button>
          <p className="settings-mock-note">
            Prototipe UI — PIN tidak disimpan atau memvalidasi akses nyata.
          </p>
        </Card>
      </div>
    </section>
  );
}

function ProfileScreen({ onBack }: { onBack: () => void }) {
  const [profileName, setProfileName] = useState("percobaan");
  const [accountType, setAccountType] = useState("Pribadi");
  const [saved, setSaved] = useState(false);

  return (
    <section className="management-screen">
      <header className="management-header management-header--simple">
        <button aria-label="Kembali" onClick={onBack} type="button">
          ←
        </button>
        <div>
          <span>AKUN &amp; PROFIL</span>
          <h2>Edit Profil</h2>
        </div>
      </header>

      <div className="management-content">
        <Card className="csv-card">
          <FormField label="Nama Profil" onChange={setProfileName} value={profileName} />
          <div className="management-field">
            <span>Tipe Akun</span>
            <Segmented onChange={setAccountType} options={["Pribadi", "Bisnis"]} value={accountType} />
          </div>
          <FormField label="Email Sinkronisasi" onChange={() => undefined} value="arl829701@gmail.com" />
          <Button onClick={() => setSaved(true)}>Simpan Profil</Button>
          {saved && (
            <p className="settings-mock-note">
              Prototipe UI — perubahan profil hanya tampil di layar ini.
            </p>
          )}
        </Card>
      </div>
    </section>
  );
}

function NotificationsScreen({ onClose }: { onClose: () => void }) {
  const [linkNotice, setLinkNotice] = useState<string | null>(null);

  const items = [
    {
      title: "Mata Uang",
      body: "Tahu ga, kalian bisa ganti mata uang lebih banyak pilihannya di update terbaru ini? buka pengaturan -> Tampilan dan Format",
      date: "31 Okt 2026, 09:23",
      hasLink: false,
    },
    {
      title: "Upgrade Pro Mahal",
      body: "kalo 29rb per bulan berat, coba yang 1 tahun, itu setara 12500/bulan. lebih mahal pertam...",
      date: "14 Agu 2026, 21:10",
      hasLink: false,
    },
    {
      title: "App Kasir Gratis",
      body: "Kalo kamu punya warung atau usaha lainnya, ini cocok banget, gak ribet seting ini itu, install langsung pake. cobain deh klik notif ini ya.",
      date: "08 Jul 2026, 15:00",
      hasLink: true,
    },
    {
      title: "Tagih hutang sekali klik",
      body: 'Yg punya hutang lebih galak dari yg dihutangin? Tagih aja pakai "Tagih-in" by Install-in. ada auto chat ke whatsapp',
      date: "26 Jun 2026, 10:45",
      hasLink: true,
    },
  ];

  return (
    <section aria-label="Pemberitahuan" className="management-screen">
      <header className="management-header">
        <button aria-label="Tutup Pemberitahuan" onClick={onClose} type="button">
          ←
        </button>
        <div>
          <span>INFO &amp; PROMO</span>
          <h2>Pemberitahuan</h2>
        </div>
        <button className="management-header__action" onClick={onClose} type="button">
          Tutup
        </button>
      </header>

      <div className="management-content">
        {items.map((item) => (
          <Card className="promo-notice-card" key={item.title}>
            <strong>{item.title}</strong>
            <p>{item.body}</p>
            <div className="promo-notice-footer">
              <small>{item.date}</small>
              {item.hasLink && (
                <button onClick={() => setLinkNotice(item.title)} type="button">
                  Buka Tautan
                </button>
              )}
            </div>
          </Card>
        ))}

        {linkNotice && (
          <p className="settings-mock-note">
            Prototipe UI — &ldquo;{linkNotice}&rdquo; tidak membuka tautan eksternal.
          </p>
        )}

        <Button onClick={onClose} variant="secondary">
          Tutup
        </Button>
      </div>
    </section>
  );
}

function SettingsPanel({ onClose }: { onClose: () => void }) {
  const [activeGroup, setActiveGroup] = useState<string | null>(null);
  const [management, setManagement] = useState<ManagementKind | null>(null);
  const [logoutConfirm, setLogoutConfirm] = useState(false);
  const [deleteConfirm, setDeleteConfirm] = useState(false);
  const [balanceAdjustOpen, setBalanceAdjustOpen] = useState(false);
  const [adjustedBalance, setAdjustedBalance] = useState("0");
  const [adjustNote, setAdjustNote] = useState("");
  const [toggles, setToggles] = useState<Record<string, boolean>>({
    autoImport: false,
    replyNotification: false,
    biometric: false,
  });

  const group = settingGroups.find((item) => item.id === activeGroup);

  if (management === "wallets") {
    return <WalletsScreen onBack={() => setManagement(null)} />;
  }

  if (management === "categories") {
    return <CategoriesScreen onBack={() => setManagement(null)} />;
  }

  if (management === "budgets") {
    return <BudgetsScreen onBack={() => setManagement(null)} />;
  }

  if (management === "savings") {
    return <SavingsScreen onBack={() => setManagement(null)} />;
  }

  if (management === "recurring") {
    return <RecurringScreen onBack={() => setManagement(null)} />;
  }

  if (management === "csv") {
    return <CsvImportScreen onBack={() => setManagement(null)} />;
  }

  if (management === "web") {
    return <WebPairingScreen onBack={() => setManagement(null)} />;
  }

  if (management === "telegram") {
    return <TelegramScreen onBack={() => setManagement(null)} />;
  }

  if (management === "pro") {
    return <ProPaywallScreen onBack={() => setManagement(null)} />;
  }

  if (management === "pinSetup" || management === "pinUnlock") {
    return (
      <PinScreen
        mode={management === "pinSetup" ? "setup" : "unlock"}
        onBack={() => setManagement(null)}
        onSwitchMode={() => setManagement(management === "pinSetup" ? "pinUnlock" : "pinSetup")}
      />
    );
  }

  if (management === "profile") {
    return <ProfileScreen onBack={() => setManagement(null)} />;
  }

  return (
    <section aria-label="Pengaturan" className="settings-screen">
      <header className="settings-screen__header">
        <button
          aria-label={group ? "Kembali ke pengaturan" : "Tutup pengaturan"}
          onClick={() => (group ? setActiveGroup(null) : onClose())}
          type="button"
        >
          <span aria-hidden="true">←</span>
        </button>
        <div>
          <span>{group ? "PENGATURAN" : "CATURO"}</span>
          <h2>{group?.title ?? "Pengaturan"}</h2>
        </div>
      </header>

      <div className="settings-screen__content">
        {group ? (
          <>
            <div className="settings-intro">
              <span>
                <Icon name={group.icon} size={23} />
              </span>
              <div>
                <strong>{group.title}</strong>
                <p>{group.subtitle}</p>
              </div>
            </div>
            <div className="settings-items">
              {group.items.map((item) => {
                const isToggle = item.kind === "toggle" && item.toggleKey;
                const trailing = isToggle ? (
                  <Switch
                    checked={toggles[item.toggleKey!]}
                    label={item.title}
                    onChange={(checked) =>
                      setToggles((current) => ({ ...current, [item.toggleKey!]: checked }))
                    }
                  />
                ) : item.status ? (
                  <span className={`settings-status ${item.kind === "pro" ? "is-pro" : ""}`}>
                    {item.status}
                  </span>
                ) : (
                  <Icon name="chevron" size={18} />
                );

                const content = (
                  <>
                    <span className="settings-item__icon">
                      <Icon name={item.icon} size={21} />
                    </span>
                    <span className="settings-item__copy">
                      <strong>{item.title}</strong>
                      <small>{item.subtitle}</small>
                    </span>
                    <span className="settings-item__trailing">{trailing}</span>
                  </>
                );

                if (isToggle) {
                  return (
                    <div className="settings-item" key={item.title}>
                      {content}
                    </div>
                  );
                }

                return (
                  <button
                    className={`settings-item ${item.kind === "danger" ? "is-danger" : ""}`}
                    key={item.title}
                    onClick={() => {
                      if (item.action === "logout") setLogoutConfirm(true);
                      if (item.title === "Kelola Dompet") setManagement("wallets");
                      if (item.title === "Kelola Kategori") setManagement("categories");
                      if (item.title === "Kelola Anggaran") setManagement("budgets");
                      if (item.title === "Target Tabungan") setManagement("savings");
                      if (item.title === "Transaksi Rutin") setManagement("recurring");
                      if (item.title === "Impor dari CSV") setManagement("csv");
                      if (item.title === "Sesuaikan Saldo") setBalanceAdjustOpen(true);
                      if (item.title === "Hubungkan ke Web (PC)") setManagement("web");
                      if (item.title === "Hubungkan Bot Telegram") setManagement("telegram");
                      if (item.title === "Upgrade ke caturo Pro") setManagement("pro");
                      if (item.title === "Buat PIN Keamanan") setManagement("pinSetup");
                      if (item.title === "Edit Profil") setManagement("profile");
                      if (item.title === "Hapus akun caturo") setDeleteConfirm(true);
                    }}
                    type="button"
                  >
                    {content}
                  </button>
                );
              })}
            </div>
            <p className="settings-mock-note">
              Tampilan prototipe — perubahan akun, sinkronisasi, koneksi, dan penghapusan data tidak dijalankan.
            </p>
          </>
        ) : (
          <>
            <button
              className="settings-featured-button"
              onClick={() => setManagement("web")}
              type="button"
            >
              <Card className="settings-featured">
                <span>
                  <Icon name="card" size={24} />
                </span>
                <div>
                  <strong>Hubungkan ke Web (PC)</strong>
                  <p>Buka dashboard & laporan di PC</p>
                </div>
                <Icon name="chevron" size={19} />
              </Card>
            </button>
            <div className="settings-group-grid">
              {settingGroups.map((item) => (
                <button key={item.id} onClick={() => setActiveGroup(item.id)} type="button">
                  <span>
                    <Icon name={item.icon} size={23} />
                  </span>
                  <div>
                    <strong>{item.title}</strong>
                    <small>{item.subtitle}</small>
                  </div>
                  <Icon name="chevron" size={18} />
                </button>
              ))}
            </div>
            <button
              className="settings-featured-button"
              onClick={() => setManagement("pro")}
              type="button"
            >
              <Card className="settings-pro-card">
                <span>
                  <Icon name="star" size={23} />
                </span>
                <div>
                  <strong>Upgrade ke caturo Pro</strong>
                  <p>Mulai dari Rp12.500/bulan (Hemat s.d. 57%)</p>
                </div>
                <Chip tone="orange">Pro</Chip>
              </Card>
            </button>
          </>
        )}
      </div>

      <BottomSheet
        eyebrow="KONFIRMASI"
        onClose={() => setLogoutConfirm(false)}
        open={logoutConfirm}
        title="Keluar Akun?"
      >
        <p className="confirm-copy">
          Sesi login di HP ini akan dihapus. Data dan akun caturo tidak ikut terhapus.
        </p>
        <div className="confirm-actions">
          <Button onClick={() => setLogoutConfirm(false)} variant="secondary">
            Batal
          </Button>
          <Button onClick={() => setLogoutConfirm(false)}>Keluar</Button>
        </div>
        <p className="mock-note">Prototipe UI — tidak ada sesi yang dihapus.</p>
      </BottomSheet>

      <BottomSheet
        eyebrow="KONFIRMASI"
        onClose={() => setDeleteConfirm(false)}
        open={deleteConfirm}
        title="Hapus akun caturo?"
      >
        <p className="confirm-copy">
          Hapus akun dan seluruh data secara permanen. Tindakan ini tidak dapat dibatalkan.
        </p>
        <div className="confirm-actions">
          <Button onClick={() => setDeleteConfirm(false)} variant="secondary">
            Batal
          </Button>
          <Button onClick={() => setDeleteConfirm(false)}>Hapus Akun</Button>
        </div>
        <p className="mock-note">Prototipe UI — tidak ada akun atau data yang dihapus.</p>
      </BottomSheet>

      <BottomSheet
        eyebrow="PENYESUAIAN"
        onClose={() => setBalanceAdjustOpen(false)}
        open={balanceAdjustOpen}
        title="Sesuaikan Saldo"
      >
        <div className="management-form">
          <p className="management-sheet-copy">
            Atur saldo aktual Dompet Utama jika berbeda dengan catatan saat ini.
          </p>
          <FormField
            inputMode="numeric"
            label="Saldo Baru (Rp)"
            onChange={setAdjustedBalance}
            value={adjustedBalance}
          />
          <FormField label="Catatan Penyesuaian (Opsional)" onChange={setAdjustNote} value={adjustNote} />
          <SheetActions onCancel={() => setBalanceAdjustOpen(false)} />
        </div>
      </BottomSheet>
    </section>
  );
}

function SectionHeading({
  title,
  action,
  onAction,
}: {
  title: string;
  action: string;
  onAction?: () => void;
}) {
  return (
    <div className="dashboard-section-heading">
      <h3>{title}</h3>
      <button onClick={onAction} type="button">
        {action}
      </button>
    </div>
  );
}

function BrandMark({ className = "brand-mark-svg" }: { className?: string }) {
  return (
    <svg className={className} fill="none" viewBox="0 0 128 128" xmlns="http://www.w3.org/2000/svg">
      <rect fill="#38A3A5" height="128" rx="32" width="128" x="0" y="0" />
      <path
        d="M 80 45 A 27 27 0 1 0 80 83"
        fill="none"
        stroke="#FFFFFF"
        strokeLinecap="round"
        strokeWidth="15"
      />
      <circle cx="96" cy="32" fill="#FF9F68" r="9.5" />
    </svg>
  );
}

function HomeDashboard({
  transactions,
  onNotify,
  onOpenSettings,
  onOpenTransactions,
  onQuickTransfer,
}: {
  transactions: CaturoTransaction[];
  onNotify: (message: string) => void;
  onOpenSettings: () => void;
  onOpenTransactions: () => void;
  onQuickTransfer: () => void;
}) {
  const [balanceVisible, setBalanceVisible] = useState(true);
  const [promoVisible, setPromoVisible] = useState(true);

  const income = transactions
    .filter((item) => item.amount > 0)
    .reduce((sum, item) => sum + item.amount, 0);
  const expense = transactions
    .filter((item) => item.amount < 0)
    .reduce((sum, item) => sum + Math.abs(item.amount), 0);
  const balance = 1250000 + income - expense;
  const money = (value: number) => (balanceVisible ? formatRupiah(value) : "Rp ••••••");

  const quickActions: { label: string; icon: IconName; tone: string; run: () => void }[] = [
    { label: "Transfer", icon: "transfer", tone: "teal", run: onQuickTransfer },
    { label: "Rutin", icon: "repeat", tone: "blue", run: onQuickTransfer },
    {
      label: "Cetak PDF",
      icon: "file",
      tone: "orange",
      run: () => onNotify("Cetak PDF — contoh tampilan, belum terhubung"),
    },
    {
      label: "Telegram",
      icon: "send",
      tone: "blue",
      run: () => onNotify("Telegram — contoh tampilan, belum terhubung"),
    },
  ];

  return (
    <div className="home-dashboard">
      {promoVisible && (
        <aside className="promo-banner">
          <span className="promo-banner__icon">
            <Icon name="star" size={22} />
          </span>
          <div>
            <strong>Semua jadi lebih praktis</strong>
            <p>Kenali fitur caturo untuk bantu usahamu tumbuh.</p>
          </div>
          <button
            onClick={() => {
              setPromoVisible(false);
              onNotify("Promo ditutup");
            }}
            type="button"
          >
            Tutup
          </button>
        </aside>
      )}

      <Card className="balance-card">
        <div className="balance-card__top">
          <div>
            <span className="balance-label">TOTAL SALDO</span>
            <div className="balance-value">
              <strong className="balance-count">{money(balance)}</strong>
              <button
                aria-label={balanceVisible ? "Sembunyikan total saldo" : "Tampilkan total saldo"}
                onClick={() => setBalanceVisible(!balanceVisible)}
                type="button"
              >
                <Icon name={balanceVisible ? "eye" : "eyeOff"} size={22} />
              </button>
            </div>
            <p>Seluruh dompet • Desember 2026</p>
          </div>
          <span className="balance-card__mark">
            <BrandMark />
          </span>
        </div>
        <div className="balance-stats">
          <div>
            <span>
              <i className="income-dot" />
              Pemasukan
            </span>
            <strong className="income-text">{balanceVisible ? `+${formatRupiah(income)}` : "••••••"}</strong>
          </div>
          <div>
            <span>
              <i className="expense-dot" />
              Pengeluaran
            </span>
            <strong className="expense-text">{balanceVisible ? `-${formatRupiah(expense)}` : "••••••"}</strong>
          </div>
        </div>
      </Card>

      <section className="dashboard-section">
        <SectionHeading action="Kelola" onAction={onOpenSettings} title="Dompet Saya" />
        <div className="wallet-grid">
          <button className="wallet-card" onClick={onOpenSettings} type="button">
            <span className="dashboard-icon">
              <Icon name="wallet" size={24} />
            </span>
            <span>
              <small>Dompet Utama</small>
              <strong>{money(balance)}</strong>
            </span>
            <Icon name="chevron" size={18} />
          </button>
          <button className="wallet-add" onClick={onOpenSettings} type="button">
            <span>
              <Icon name="plus" size={23} />
            </span>
            Kelola Dompet
          </button>
        </div>
      </section>

      <Card className="budget-card">
        <SectionHeading action="Kelola" onAction={onOpenSettings} title="Pantauan Anggaran" />
        <div className="budget-progress">
          <div className="budget-progress__head">
            <span>Budget Bulanan</span>
            <strong>{Math.round((expense / 800000) * 100)}%</strong>
          </div>
          <div className="budget-progress__track">
            <i style={{ width: `${Math.min(100, (expense / 800000) * 100)}%` }} />
          </div>
          <div className="budget-progress__foot">
            <span>{formatRupiah(expense)} terpakai</span>
            <span>{formatRupiah(Math.max(0, 800000 - expense))} tersisa</span>
          </div>
        </div>
      </Card>

      <button className="saving-card" onClick={onOpenSettings} type="button">
        <span className="dashboard-icon saving-card__icon">
          <Icon name="piggy" size={25} />
        </span>
        <span>
          <small>Target Tabungan</small>
          <strong>Mulai Menabung</strong>
        </span>
        <Icon name="chevron" size={21} />
      </button>

      <div aria-label="Aksi cepat" className="quick-actions">
        {quickActions.map((action) => (
          <button
            className={`quick-action quick-action--${action.tone}`}
            key={action.label}
            onClick={action.run}
            type="button"
          >
            <Icon name={action.icon} size={18} />
            <span>{action.label}</span>
          </button>
        ))}
      </div>

      <section className="dashboard-section transactions-section">
        <SectionHeading action="Lihat Semua" onAction={onOpenTransactions} title="Transaksi Terbaru" />
        <Card className="transactions-list">
          {transactions.slice(0, 4).map((item, index) => (
            <button
              className="tx-row"
              key={item.id}
              onClick={() => onNotify(`${item.name} · ${formatRupiah(item.amount)}`)}
              style={{ animationDelay: `${index * 60}ms` }}
              type="button"
            >
              <span className={`tx-row__icon ${item.amount > 0 ? "is-income" : "is-expense"}`}>
                <Icon name={item.icon} size={21} />
              </span>
              <span className="tx-row__body">
                <strong>{item.name}</strong>
                <small>{item.time}</small>
              </span>
              <span className="tx-row__amount">
                <strong className={item.amount > 0 ? "income-text" : "expense-text"}>
                  {item.amount > 0 ? "+" : "-"}
                  {formatRupiah(item.amount)}
                </strong>
                <small>{item.category}</small>
              </span>
            </button>
          ))}
          {transactions.length === 0 && (
            <div className="transactions-empty">
              <span>
                <Icon name="receipt" size={24} />
              </span>
              <div>
                <strong>Belum ada transaksi</strong>
                <p>Transaksi terbarumu akan muncul di sini.</p>
              </div>
            </div>
          )}
        </Card>
      </section>
    </div>
  );
}

function FinancialReport() {
  const [period, setPeriod] = useState("Harian");
  const [walletFilter, setWalletFilter] = useState("Dompet Utama");
  const periods = ["Harian", "Mingguan", "Bulanan", "Custom"];
  const dateLabel =
    period === "Harian"
      ? "Hari ini — Sabtu, 12 Des 2026"
      : period === "Mingguan"
        ? "7–13 Desember 2026"
        : period === "Bulanan"
          ? "Desember 2026"
          : "Pilih periode custom";

  return (
    <div className="report-screen-content">
      <Card className="report-export-banner">
        <span>
          <Icon name="card" size={22} />
        </span>
        <div>
          <strong>Export PDF &amp; Excel lengkap via PC</strong>
          <p>Hubungkan HP ke Web Dashboard caturo</p>
        </div>
        <Icon name="chevron" size={18} />
      </Card>

      <div className="report-periods" role="tablist" aria-label="Periode laporan">
        {periods.map((item) => (
          <button
            aria-selected={period === item}
            className={period === item ? "is-active" : ""}
            key={item}
            onClick={() => setPeriod(item)}
            role="tab"
            type="button"
          >
            {item}
          </button>
        ))}
      </div>

      <div className="report-date-nav">
        <button aria-label="Periode sebelumnya" type="button">
          ←
        </button>
        <strong>{dateLabel}</strong>
        <button aria-label="Periode berikutnya" type="button">
          →
        </button>
      </div>

      <div className="report-filter-block">
        <div className="report-filter-row">
          <Icon name="wallet" size={18} />
          {["Semua", "Dompet Utama"].map((item) => (
            <button
              className={walletFilter === item ? "is-active" : ""}
              key={item}
              onClick={() => setWalletFilter(item)}
              type="button"
            >
              {item}
            </button>
          ))}
        </div>
        <div className="report-filter-row report-filter-row--income">
          <Icon name="chart" size={18} />
          {["Semua", "Gaji & Bonus", "Lain-lain", "Penjualan"].map((item) => (
            <button key={item} type="button">
              {item}
            </button>
          ))}
        </div>
        <div className="report-filter-row report-filter-row--expense">
          <Icon name="chart" size={18} />
          {["Semua", "Belanja & Hiburan", "Biaya Transfer"].map((item, index) => (
            <button className={index === 2 ? "is-active" : ""} key={item} type="button">
              {item}
            </button>
          ))}
        </div>
      </div>

      <Card className="cashflow-card">
        <h3>Tren Alur Kas (Pemasukan vs Pengeluaran)</h3>
        <div className="cashflow-chart" aria-label="Grafik tren alur kas bernilai nol">
          <div className="chart-y-labels">
            <span>10k</span>
            <span>6.7k</span>
            <span>3.3k</span>
            <span>0</span>
          </div>
          <div className="chart-plot">
            <i />
            <i />
            <i />
            <i className="chart-zero-line" />
            <div className="chart-x-labels">
              {["12/12", "12/12", "12/12", "12/12", "12/12", "12/12"].map((label, index) => (
                <span key={`${label}-${index}`}>{label}</span>
              ))}
            </div>
          </div>
        </div>
      </Card>

      <Card className="report-summary-card">
        <div>
          <span>Pemasukan</span>
          <strong className="income-text">Rp 0</strong>
        </div>
        <div>
          <span>Pengeluaran</span>
          <strong className="report-expense-value">Rp 0</strong>
        </div>
        <div className="report-net">
          <span>Laba Bersih</span>
          <strong>Rp 0</strong>
        </div>
      </Card>

      <Card className="category-bar-card">
        <div className="report-card-heading">
          <div>
            <span>RINGKASAN KATEGORI</span>
            <h3>Pengeluaran per Kategori</h3>
          </div>
          <Chip tone="orange">Rp 0</Chip>
        </div>
        {["Belanja & Hiburan", "Biaya Transfer", "Lain-lain", "Transportasi"].map((item) => (
          <div className="category-bar-row" key={item}>
            <div>
              <span>{item}</span>
              <strong>Rp 0</strong>
            </div>
            <i>
              <b />
            </i>
          </div>
        ))}
      </Card>

      <Card className="report-empty-card">
        <span>
          <Icon name="chart" size={28} />
        </span>
        <h3>Belum ada data untuk periode ini</h3>
        <p>Coba pilih periode lain atau mulai mencatat transaksi baru.</p>
      </Card>

      <div className="report-actions">
        <Button variant="secondary">
          <Icon name="file" size={18} />
          Export PDF
        </Button>
        <Button variant="secondary">
          <Icon name="file" size={18} />
          Export Excel
        </Button>
        <Button className="share-report-button">
          <Icon name="send" size={19} />
          Bagikan Laporan
        </Button>
      </div>
      <p className="powered-by">Powered by Install-In</p>
    </div>
  );
}

type CalculatorId = "subscriptions" | "compound" | "age" | "smoking";

function CalculatorField({
  label,
  value,
  min,
  max,
  step = 1,
  prefix,
  suffix,
  minLabel,
  maxLabel,
  onChange,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  prefix?: string;
  suffix?: string;
  minLabel: string;
  maxLabel: string;
  onChange: (value: number) => void;
}) {
  return (
    <div className="calculator-field">
      <label>
        <span>{label}</span>
        <div>
          {prefix && <strong>{prefix}</strong>}
          <input
            inputMode="numeric"
            max={max}
            min={min}
            onChange={(event) => onChange(Number(event.target.value))}
            step={step}
            type="number"
            value={value}
          />
          {suffix && <small>{suffix}</small>}
        </div>
      </label>
      <input
        aria-label={`${label} slider`}
        max={max}
        min={min}
        onChange={(event) => onChange(Number(event.target.value))}
        step={step}
        type="range"
        value={value}
      />
      <div className="range-labels">
        <span>{minLabel}</span>
        <span>{maxLabel}</span>
      </div>
    </div>
  );
}

function CalculatorSheet({
  calculator,
  onClose,
}: {
  calculator: CalculatorId | null;
  onClose: () => void;
}) {
  const [subscriptionMonthly, setSubscriptionMonthly] = useState(150000);
  const [subscriptionCount, setSubscriptionCount] = useState(3);
  const [subscriptionYears, setSubscriptionYears] = useState(5);
  const [initialInvestment, setInitialInvestment] = useState(5000000);
  const [monthlyInvestment, setMonthlyInvestment] = useState(1000000);
  const [annualRate, setAnnualRate] = useState(8);
  const [investmentYears, setInvestmentYears] = useState(10);
  const [currentAge, setCurrentAge] = useState(30);
  const [lifeExpectancy, setLifeExpectancy] = useState(75);
  const [packsPerDay, setPacksPerDay] = useState(1);
  const [packPrice, setPackPrice] = useState(30000);
  const [calculated, setCalculated] = useState(false);

  const money = (value: number) => `Rp ${Math.round(value).toLocaleString("id-ID")}`;
  const subscriptionMonthlyTotal = subscriptionMonthly * subscriptionCount;
  const subscriptionAnnual = subscriptionMonthlyTotal * 12;
  const subscriptionLifetime = subscriptionAnnual * subscriptionYears;
  const months = investmentYears * 12;
  const monthlyRate = annualRate / 100 / 12;
  const compoundFuture =
    initialInvestment * Math.pow(1 + monthlyRate, months) +
    monthlyInvestment * ((Math.pow(1 + monthlyRate, months) - 1) / monthlyRate);
  const compoundCapital = initialInvestment + monthlyInvestment * months;
  const remainingYears = Math.max(0, lifeExpectancy - currentAge);
  const ageUsed = Math.min(100, Math.round((currentAge / lifeExpectancy) * 100));
  const smokingDaily = packsPerDay * packPrice;
  const smokingAnnual = smokingDaily * 365;
  const smokingTenYears = smokingAnnual * 10;
  const daysLost = Math.round(packsPerDay * 0.14 * 365 * 10);

  const meta: Record<CalculatorId, { title: string; subtitle: string; icon: IconName }> = {
    subscriptions: {
      title: "Jebakan Langganan",
      subtitle: "Langganan bulanan → total tahunan",
      icon: "repeat",
    },
    compound: {
      title: "Bunga Majemuk",
      subtitle: "Mulai investasi lebih awal → pensiun kaya",
      icon: "chart",
    },
    age: {
      title: "Realita Usia",
      subtitle: "Berapa persen hidupmu sudah terpakai",
      icon: "clock",
    },
    smoking: {
      title: "Biaya Rokok",
      subtitle: "Bungkus/hari → uang + umur hilang",
      icon: "flame",
    },
  };

  const title = calculator ? meta[calculator].title : "";

  return (
    <BottomSheet eyebrow="KALKULATOR REALITA" onClose={onClose} open={calculator !== null} title={title}>
      {calculator && (
        <div className="calculator-sheet-content">
          <div className="calculator-sheet-intro">
            <span>
              <Icon name={meta[calculator].icon} size={23} />
            </span>
            <p>{meta[calculator].subtitle}</p>
          </div>

          {calculator === "subscriptions" && (
            <>
              <CalculatorField
                label="BIAYA LANGGANAN PER BULAN"
                max={2000000}
                maxLabel="Rp 2 Juta"
                min={0}
                minLabel="Rp 0"
                onChange={setSubscriptionMonthly}
                prefix="Rp"
                step={10000}
                suffix="/ langganan"
                value={subscriptionMonthly}
              />
              <CalculatorField
                label="JUMLAH LANGGANAN"
                max={20}
                maxLabel="20"
                min={1}
                minLabel="1"
                onChange={setSubscriptionCount}
                suffix="langganan"
                value={subscriptionCount}
              />
              <CalculatorField
                label="DURASI BERLANGGANAN"
                max={20}
                maxLabel="20 Tahun"
                min={1}
                minLabel="1 Tahun"
                onChange={setSubscriptionYears}
                suffix="tahun"
                value={subscriptionYears}
              />
              <div className={`calculator-results ${calculated ? "is-calculated" : ""}`}>
                <div>
                  <span>Biaya per Bulan</span>
                  <strong>{money(subscriptionMonthlyTotal)}</strong>
                </div>
                <div>
                  <span>Biaya per Tahun</span>
                  <strong>{money(subscriptionAnnual)}</strong>
                </div>
                <div>
                  <span>Total {subscriptionYears} Tahun</span>
                  <strong>{money(subscriptionLifetime)}</strong>
                </div>
              </div>
            </>
          )}

          {calculator === "compound" && (
            <>
              <CalculatorField
                label="INVESTASI AWAL"
                max={100000000}
                maxLabel="Rp 100 Juta"
                min={0}
                minLabel="Rp 0"
                onChange={setInitialInvestment}
                prefix="Rp"
                step={500000}
                value={initialInvestment}
              />
              <CalculatorField
                label="SETORAN BULANAN"
                max={10000000}
                maxLabel="Rp 10 Juta"
                min={0}
                minLabel="Rp 0"
                onChange={setMonthlyInvestment}
                prefix="Rp"
                step={100000}
                suffix="/ bulan"
                value={monthlyInvestment}
              />
              <CalculatorField
                label="IMBAL HASIL PER TAHUN"
                max={20}
                maxLabel="20%"
                min={1}
                minLabel="1%"
                onChange={setAnnualRate}
                suffix="%"
                value={annualRate}
              />
              <CalculatorField
                label="DURASI INVESTASI"
                max={40}
                maxLabel="40 Tahun"
                min={1}
                minLabel="1 Tahun"
                onChange={setInvestmentYears}
                suffix="tahun"
                value={investmentYears}
              />
              <div className={`calculator-results ${calculated ? "is-calculated" : ""}`}>
                <div>
                  <span>Total Modal</span>
                  <strong>{money(compoundCapital)}</strong>
                </div>
                <div>
                  <span>Nilai Akhir</span>
                  <strong>{money(compoundFuture)}</strong>
                </div>
                <div>
                  <span>Keuntungan Bunga</span>
                  <strong>{money(compoundFuture - compoundCapital)}</strong>
                </div>
              </div>
            </>
          )}

          {calculator === "age" && (
            <>
              <CalculatorField
                label="USIA SAAT INI"
                max={80}
                maxLabel="80 Tahun"
                min={18}
                minLabel="18 Tahun"
                onChange={setCurrentAge}
                suffix="tahun"
                value={currentAge}
              />
              <CalculatorField
                label="HARAPAN HIDUP"
                max={100}
                maxLabel="100 Tahun"
                min={40}
                minLabel="40 Tahun"
                onChange={setLifeExpectancy}
                suffix="tahun"
                value={lifeExpectancy}
              />
              <div className={`calculator-results ${calculated ? "is-calculated" : ""}`}>
                <div>
                  <span>Usia Saat Ini</span>
                  <strong>{currentAge} Tahun</strong>
                </div>
                <div>
                  <span>Sisa Waktu</span>
                  <strong>{remainingYears} Tahun</strong>
                </div>
                <div>
                  <span>Hidup Terpakai</span>
                  <strong>{ageUsed}%</strong>
                </div>
              </div>
            </>
          )}

          {calculator === "smoking" && (
            <>
              <CalculatorField
                label="BUNGKUS ROKOK PER HARI"
                max={5}
                maxLabel="5 bungkus / hari"
                min={0}
                minLabel="0"
                onChange={setPacksPerDay}
                step={0.5}
                suffix="bungkus / hari"
                value={packsPerDay}
              />
              <CalculatorField
                label="HARGA PER BUNGKUS"
                max={100000}
                maxLabel="Rp 100.000"
                min={5000}
                minLabel="Rp 5.000"
                onChange={setPackPrice}
                prefix="Rp"
                step={1000}
                suffix="/ bungkus"
                value={packPrice}
              />
              <div className={`calculator-results ${calculated ? "is-calculated" : ""}`}>
                <div>
                  <span>Biaya per Hari</span>
                  <strong>{money(smokingDaily)}</strong>
                </div>
                <div>
                  <span>Biaya per Tahun</span>
                  <strong>{money(smokingAnnual)}</strong>
                </div>
                <div>
                  <span>Uang Terbakar 10 Tahun</span>
                  <strong>{money(smokingTenYears)}</strong>
                </div>
                <div>
                  <span>Hari Hidup Hilang</span>
                  <strong>{daysLost} Hari</strong>
                </div>
              </div>
            </>
          )}

          <button className="calculate-button" onClick={() => setCalculated(true)} type="button">
            HITUNG
          </button>
        </div>
      )}
    </BottomSheet>
  );
}

function RealityCheck() {
  const [calculator, setCalculator] = useState<CalculatorId | null>(null);
  const calculators: Array<{
    id: CalculatorId;
    title: string;
    subtitle: string;
    icon: IconName;
    tone: string;
  }> = [
    {
      id: "subscriptions",
      title: "Jebakan Langganan",
      subtitle: "Langganan bulanan → total tahunan",
      icon: "repeat",
      tone: "blue",
    },
    {
      id: "compound",
      title: "Bunga Majemuk",
      subtitle: "Mulai investasi lebih awal → pensiun kaya",
      icon: "chart",
      tone: "teal",
    },
    {
      id: "age",
      title: "Realita Usia",
      subtitle: "Berapa persen hidupmu sudah terpakai",
      icon: "clock",
      tone: "orange",
    },
    {
      id: "smoking",
      title: "Biaya Rokok",
      subtitle: "Bungkus/hari → uang + umur hilang",
      icon: "flame",
      tone: "red",
    },
  ];

  return (
    <div className="reality-screen-content">
      <p className="reality-tagline">Jujur tanpa filter soal keuanganmu</p>

      <div className="reality-section-title">
        <span>
          <Icon name="sparkles" size={21} />
        </span>
        <div>
          <h3>Insight Spesial Untukmu</h3>
          <p>Berdasarkan data pengeluaranmu bulan ini</p>
        </div>
      </div>

      <Card className="reality-insight-card">
        <span>
          <Icon name="chart" size={25} />
        </span>
        <h3>Dompetmu aman sejauh ini!</h3>
        <p>Tapi yakin nggak ada kategori pengeluaran yang mau kamu tes ombak?</p>
        <Button>
          <Icon name="sliders" size={19} />
          Pilih Kategoriku Sendiri
        </Button>
      </Card>

      <div className="reality-section-title">
        <span>
          <Icon name="sliders" size={21} />
        </span>
        <div>
          <h3>Kalkulator Realita</h3>
          <p>Mainkan, hitung, dan share ke temanmu</p>
        </div>
      </div>

      <span className="reality-group-label">Keuangan &amp; Waktu Hidup</span>
      <div className="calculator-grid">
        {calculators.map((item) => (
          <button
            className={`calculator-card calculator-card--${item.tone}`}
            key={item.id}
            onClick={() => setCalculator(item.id)}
            type="button"
          >
            <span>
              <Icon name={item.icon} size={25} />
            </span>
            <strong>{item.title}</strong>
            <small>{item.subtitle}</small>
          </button>
        ))}
      </div>

      <CalculatorSheet calculator={calculator} onClose={() => setCalculator(null)} />
    </div>
  );
}

type TransactionMode = "manual" | "voice" | "scan";
type VoiceStage = "prompt" | "listening";

function TransactionScreen({
  initialMode,
  onClose,
  onNotify,
  onSave,
}: {
  initialMode: TransactionMode;
  onClose: () => void;
  onNotify: (message: string) => void;
  onSave: (item: CaturoTransaction) => void;
}) {
  const [mode, setMode] = useState<TransactionMode>(initialMode);
  const [voiceStage, setVoiceStage] = useState<VoiceStage>("prompt");
  const [type, setType] = useState("Pengeluaran");
  const [amount, setAmount] = useState("0");
  const [wallet, setWallet] = useState("Dompet Utama");
  const [category, setCategory] = useState("");
  const [note, setNote] = useState("");
  const [date, setDate] = useState("2026-12-12");
  const [categoryOpen, setCategoryOpen] = useState(false);
  const [permissionOpen, setPermissionOpen] = useState(false);

  const categories =
    type === "Pengeluaran"
      ? expenseCategories
      : ["Gaji & Bonus", "Penjualan", "Uang Saku", "Lain-lain", "Lainnya", "Tambah"];

  const prefillFromVoice = () => {
    setType("Pemasukan");
    setAmount("15000");
    setWallet("Dompet Utama");
    setCategory("Penjualan");
    setNote("Jual nasi bungkus");
    setDate("2026-12-12");
    setVoiceStage("prompt");
    setMode("manual");
  };

  const chooseMode = (nextMode: TransactionMode) => {
    setMode(nextMode);
    if (nextMode === "voice") setVoiceStage("prompt");
  };

  return (
    <section aria-label="Catat Transaksi" className="transaction-screen">
      <header className="transaction-header">
        <button aria-label="Tutup Catat Transaksi" onClick={onClose} type="button">
          ←
        </button>
        <div>
          <span>CATURO</span>
          <h2>Catat Transaksi</h2>
        </div>
      </header>

      <div className="transaction-content">
        {mode === "voice" && (
          <div className="voice-flow">
            {voiceStage === "prompt" ? (
              <Card className="voice-prompt-card">
                <div className="voice-title">
                  <span>
                    <Icon name="sparkles" size={23} />
                  </span>
                  <div>
                    <small>ASISTEN SUARA</small>
                    <h3>Coba ucapkan...</h3>
                  </div>
                </div>
                <div className="voice-samples">
                  {[
                    ["wallet", '"Jual nasi bungkus 15 ribu"'],
                    ["card", '"Kulakan bahan setengah juta"'],
                    ["sparkles", '"Token listrik 50 ribu"'],
                    ["user", '"Gaji karyawan sejuta"'],
                  ].map(([iconName, phrase]) => (
                    <ListRow
                      icon={<Icon name={iconName as IconName} size={20} />}
                      key={phrase}
                      title={phrase}
                    />
                  ))}
                </div>
                <p className="voice-tip">Tips: Sebutkan barang + nominal uangnya.</p>
              </Card>
            ) : (
              <Card className="listening-card">
                <div className="listening-orb">
                  <Icon name="mic" size={35} />
                </div>
                <h3>Mendengarkan...</h3>
                <p>Ucapkan barang atau kegiatan, lalu nominal uangnya.</p>
                <div aria-hidden="true" className="sound-bars">
                  <i />
                  <i />
                  <i />
                  <i />
                  <i />
                </div>
                <Button
                  onClick={() => {
                    prefillFromVoice();
                    onNotify("Ucapan dikenali: Jual nasi bungkus 15 ribu");
                  }}
                >
                  Berhenti mendengarkan
                </Button>
                <small>Prototipe UI — mikrofon tidak merekam suara.</small>
              </Card>
            )}
            <p className="powered-by">Powered by Install-In</p>
          </div>
        )}

        {mode === "manual" && (
          <div className="transaction-form">
            <Segmented onChange={setType} options={["Pengeluaran", "Pemasukan"]} value={type} />

            <label className="transaction-amount">
              <span>Nominal</span>
              <div>
                <strong>Rp</strong>
                <input
                  aria-label="Nominal transaksi"
                  inputMode="numeric"
                  onChange={(event) => setAmount(event.target.value)}
                  value={amount}
                />
              </div>
            </label>

            <div className="transaction-field-group">
              <span>Pilih Dompet (opsional)</span>
              <Card className="transaction-choice-card">
                <ListRow
                  icon={<Icon name="wallet" size={22} />}
                  onClick={() => setWallet(wallet ? "" : "Dompet Utama")}
                  subtitle={wallet ? "Utama" : "Tanpa dompet"}
                  title={wallet || "Tanpa dompet"}
                  trailing={wallet ? <Chip tone="teal">Dipilih</Chip> : <Icon name="chevron" size={18} />}
                />
              </Card>
            </div>

            <div className="transaction-field-group">
              <span>Kategori</span>
              <button className="category-select-button" onClick={() => setCategoryOpen(true)} type="button">
                <span>
                  <Icon name={type === "Pengeluaran" ? "card" : "chart"} size={22} />
                </span>
                <div>
                  <strong>{category || "Pilih kategori"}</strong>
                  <small>Semua Kategori</small>
                </div>
                <Icon name="chevron" size={18} />
              </button>
            </div>

            <FormField label="Catatan (opsional)" onChange={setNote} value={note} />

            <label className="management-field">
              <span>Tanggal Transaksi</span>
              <input onChange={(event) => setDate(event.target.value)} type="date" value={date} />
            </label>

            <button
              className="inline-mic-button"
              onClick={() => {
                setVoiceStage("prompt");
                setMode("voice");
              }}
              type="button"
            >
              <span>
                <Icon name="mic" size={23} />
              </span>
              <div>
                <strong>Isi dengan suara</strong>
                <small>Ketuk mikrofon untuk mulai bicara</small>
              </div>
            </button>

            <Button
              className="save-transaction-button"
              onClick={() => {
                const numeric = Number(amount.replace(/\D/g, ""));
                if (!numeric || numeric <= 0) {
                  onNotify("Nominal transaksi belum diisi");
                  return;
                }
                onSave({
                  id: Date.now(),
                  name: note.trim() || category || "Transaksi",
                  amount: type === "Pemasukan" ? numeric : -numeric,
                  category: category || (type === "Pemasukan" ? "Penjualan" : "Belanja"),
                  icon: type === "Pemasukan" ? "chart" : "card",
                  time: "Baru saja",
                });
                onClose();
              }}
            >
              Simpan Transaksi
            </Button>
          </div>
        )}

        {mode === "scan" && (
          <div className="scan-flow">
            <Card className="scan-source-card">
              <div className="voice-title">
                <span>
                  <Icon name="receipt" size={23} />
                </span>
                <div>
                  <small>SCAN NOTA</small>
                  <h3>Pilih sumber gambar untuk scan nota</h3>
                </div>
              </div>
              <div className="scan-source-grid">
                <button onClick={() => setPermissionOpen(true)} type="button">
                  <span>
                    <Icon name="camera" size={29} />
                  </span>
                  <strong>Kamera</strong>
                  <small>Ambil foto nota sekarang</small>
                </button>
                <button onClick={() => setPermissionOpen(true)} type="button">
                  <span>
                    <Icon name="image" size={29} />
                  </span>
                  <strong>Galeri</strong>
                  <small>Pilih foto dari perangkat</small>
                </button>
              </div>
              <div className="permission-notice">
                <Icon name="shield" size={20} />
                <p>
                  caturo memerlukan izin kamera atau galeri hanya saat kamu memilih sumber gambar.
                </p>
              </div>
            </Card>
          </div>
        )}
      </div>

      <nav aria-label="Mode pencatatan transaksi" className="transaction-mode-nav">
        <button
          className={mode === "manual" ? "is-active" : ""}
          onClick={() => chooseMode("manual")}
          type="button"
        >
          <Icon name="file" size={22} />
          <span>Manual</span>
        </button>
        <button
          aria-label={voiceStage === "listening" ? "Berhenti mendengarkan" : "Bicara"}
          className={`transaction-main-mic ${mode === "voice" ? "is-active" : ""}`}
          onClick={() => {
            setMode("voice");
            setVoiceStage((current) => (current === "listening" ? "prompt" : "listening"));
          }}
          type="button"
        >
          <Icon name="mic" size={29} />
          <span>Bicara</span>
          <small>Ketuk / tahan</small>
        </button>
        <button
          className={mode === "scan" ? "is-active" : ""}
          onClick={() => chooseMode("scan")}
          type="button"
        >
          <Icon name="receipt" size={22} />
          <span>Scan Nota (2/2)</span>
        </button>
      </nav>

      <BottomSheet
        eyebrow={type.toUpperCase()}
        onClose={() => setCategoryOpen(false)}
        open={categoryOpen}
        title="Semua Kategori"
      >
        <div className="transaction-category-grid">
          {categories.map((item, index) => (
            <button
              className={category === item ? "is-selected" : ""}
              key={`${item}-${index}`}
              onClick={() => {
                setCategory(item);
                setCategoryOpen(false);
              }}
              type="button"
            >
              <span>
                <Icon name={index % 2 ? "sliders" : type === "Pengeluaran" ? "card" : "chart"} size={21} />
              </span>
              <strong>{item}</strong>
            </button>
          ))}
        </div>
        <Button onClick={() => setCategoryOpen(false)} variant="secondary">
          Tutup sheet
        </Button>
      </BottomSheet>

      <BottomSheet
        eyebrow="IZIN KAMERA"
        onClose={() => setPermissionOpen(false)}
        open={permissionOpen}
        title="Izinkan caturo mengambil gambar dan merekam video?"
      >
        <div className="permission-actions">
          <Button onClick={() => setPermissionOpen(false)}>Saat aplikasi digunakan</Button>
          <Button onClick={() => setPermissionOpen(false)} variant="secondary">
            Hanya kali ini
          </Button>
          <Button onClick={() => setPermissionOpen(false)} variant="ghost">
            Jangan izinkan
          </Button>
        </div>
        <p className="mock-note">Prototipe UI — tidak ada izin perangkat yang diminta.</p>
      </BottomSheet>
    </section>
  );
}

type ChatTone = "teal" | "orange" | "blue";
type ChatMessage = { id: number; sender: "user" | "ai"; text: string; tone?: ChatTone };

function AssistantChat({ onNotify }: { onNotify: (message: string) => void }) {
  const [messages, setMessages] = useState<ChatMessage[]>([
    {
      id: 1,
      sender: "ai",
      tone: "teal",
      text: "Halo! Aku asisten caturo. Cerita soal keuangan usahamu, nanti aku bantu lihat polanya. 😊",
    },
  ]);
  const [input, setInput] = useState("");
  const [typing, setTyping] = useState(false);
  const [recording, setRecording] = useState(false);
  const endRef = useRef<HTMLDivElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages, typing]);

  useEffect(() => {
    return () => {
      if (timer.current) clearTimeout(timer.current);
    };
  }, []);

  const answer = (text: string): ChatMessage => {
    const query = text.toLowerCase();
    let body =
      "Coba cerita lebih detail: pemasukan, pengeluaran, dan target yang mau kamu capai. Aku siap bantu ringkas.";
    let tone: ChatTone = "teal";

    if (query.includes("roast") || query.includes("kritik") || query.includes("jujur")) {
      body = "Jujur nih: kulakan bahan Rp 480K dan token listrik Rp 50K hari ini. Kalau diulang tiap minggu, kasmu bisa kering sebelum akhir bulan. Yuk atur jatahnya. 🔥";
      tone = "orange";
    } else if (query.includes("semangat") || query.includes("puji")) {
      body = "Keren! Kamu sudah mulai nyatat transaksi dengan rapi. Konsistensi kecil gini yang bikin usaha kecil makin terarah. Lanjut! 💪";
      tone = "teal";
    } else if (query.includes("hemat") || query.includes("tips") || query.includes("saran")) {
      body = "Coba tiga langkah: (1) pisahkan uang usaha & pribadi, (2) catat tiap kulakan, (3) cek anggaran tiap Jumat. Hematnya biasanya muncul dari yang kecil-kecil. 💡";
      tone = "blue";
    } else if (query.includes("invest") || query.includes("tabung") || query.includes("investasi")) {
      body = "Mulai dari target tabungan dulu, baru investasi. Sisihkan 10% dari tiap penjualan sebelum dipakai. Nanti aku bantu hitung di menu Realita. 📈";
      tone = "blue";
    }

    return { id: Date.now(), sender: "ai", tone, text: body };
  };

  const send = (text = input) => {
    const value = text.trim();
    if (!value || typing) return;
    setMessages((current) => [...current, { id: Date.now(), sender: "user", text: value }]);
    setInput("");
    setTyping(true);
    timer.current = setTimeout(() => {
      setMessages((current) => [...current, answer(value)]);
      setTyping(false);
    }, 650);
  };

  const startVoice = () => {
    if (recording || typing) return;
    setRecording(true);
    onNotify("Mendengarkan... (contoh tampilan)");
    timer.current = setTimeout(() => {
      setRecording(false);
      setInput("Jual nasi bungkus 15 ribu");
      onNotify("Ucapan tersalin ke kolom chat");
    }, 1400);
  };

  const quickPrompts = ["Roast pengeluaranmu 🔥", "Kasih semangat 💪", "Tips hemat 💡", "Cara investasi 📈"];

  return (
    <div className="chat-screen">
      <div className="chat-pro-banner">
        <span>
          <Icon name="star" size={20} />
        </span>
        <div>
          <strong>Asisten lebih pintar dengan Pro</strong>
          <small>Contoh tampilan — tidak ada pembayaran sungguhan.</small>
        </div>
        <button onClick={() => onNotify("Pro — contoh tampilan")} type="button">
          Upgrade
        </button>
      </div>

      <div aria-live="polite" className="chat-list">
        {messages.map((message) => (
          <div className={`chat-row chat-row--${message.sender}`} key={message.id}>
            {message.sender === "ai" && (
              <span className="chat-avatar">
                <Icon name="sparkles" size={18} />
              </span>
            )}
            <div className={`chat-bubble chat-bubble--${message.sender} chat-bubble--${message.tone ?? "teal"}`}>
              {message.sender === "ai" && (
                <span className="chat-bubble__label">
                  {message.tone === "orange" ? "MODE JUJUR" : message.tone === "blue" ? "SARAN" : "ASISTEN CATURO"}
                </span>
              )}
              <p>{message.text}</p>
            </div>
          </div>
        ))}
        {typing && (
          <div className="chat-row chat-row--ai">
            <span className="chat-avatar">
              <Icon name="sparkles" size={18} />
            </span>
            <div className="chat-typing" aria-label="Asisten menulis">
              <i />
              <i />
              <i />
            </div>
          </div>
        )}
        <div ref={endRef} />
      </div>

      <div className="chat-quick">
        {quickPrompts.map((prompt) => (
          <button key={prompt} onClick={() => send(prompt)} type="button">
            {prompt}
          </button>
        ))}
      </div>

      <div className="chat-composer">
        <button
          aria-label={recording ? "Berhenti mendengarkan" : "Bicara"}
          className={`chat-mic ${recording ? "is-recording" : ""}`}
          onClick={startVoice}
          type="button"
        >
          <Icon name="mic" size={20} />
        </button>
        <input
          aria-label="Pesan untuk asisten"
          onChange={(event) => setInput(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") send();
          }}
          placeholder={recording ? "Mendengarkan..." : "Tanya soal keuanganmu..."}
          value={input}
        />
        <button aria-label="Kirim pesan" className="chat-send" onClick={() => send()} type="button">
          <Icon name="send" size={20} />
        </button>
      </div>
      <p className="chat-note">Prototipe UI — balasan asisten sudah disimulasikan, tanpa backend.</p>
    </div>
  );
}

export default function App() {
  const [activeTab, setActiveTab] = useState("Beranda");
  const [sheet, setSheet] = useState<"inbox" | "card" | "transactions" | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [transactionOpen, setTransactionOpen] = useState(false);
  const [transactionMode, setTransactionMode] = useState<TransactionMode>("voice");
  const [notificationsOpen, setNotificationsOpen] = useState(false);
  const [syncOn, setSyncOn] = useState(false);
  const [syncing, setSyncing] = useState(false);
  const [transactions, setTransactions] = useState<CaturoTransaction[]>(seedTransactions);
  const [toast, setToast] = useState<string | null>(null);
  const toastTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const copy = screenCopy[activeTab];

  useEffect(() => {
    return () => {
      if (toastTimer.current) clearTimeout(toastTimer.current);
    };
  }, []);

  const notify = (message: string) => {
    setToast(message);
    if (toastTimer.current) clearTimeout(toastTimer.current);
    toastTimer.current = setTimeout(() => setToast(null), 2600);
  };

  const openTransaction = (mode: TransactionMode = "voice") => {
    setTransactionMode(mode);
    setTransactionOpen(true);
  };

  const saveTransaction = (item: CaturoTransaction) => {
    setTransactions((current) => [item, ...current]);
    notify(`${item.name} tersimpan`);
  };

  const sync = () => {
    if (syncing) return;
    setSyncing(true);
    setSyncOn(true);
    notify("Sinkronisasi selesai");
    setTimeout(() => setSyncing(false), 900);
  };

  return (
    <div className="app-stage">
      <main className="phone-shell">
        <header className="app-header">
          <div className="brand-lockup">
            <div className="brand-mark">
              <BrandMark />
            </div>
            <div>
              <span className="eyebrow">RUANG USAHA</span>
              <h1>percobaan</h1>
              <p>Kamis, 10 Desember 2026</p>
            </div>
          </div>
          <div className="header-actions">
            <button
              aria-label="Sinkronisasi"
              className={`${syncOn ? "is-active" : ""} ${syncing ? "is-syncing" : ""}`}
              onClick={sync}
              type="button"
            >
              <Icon name="sync" size={21} />
            </button>
            <button aria-label="Kartu bisnis" onClick={() => setSheet("card")} type="button">
              <Icon name="card" size={21} />
            </button>
            <button aria-label="Inbox" className="has-badge" onClick={() => setSheet("inbox")} type="button">
              <Icon name="bell" size={21} />
              <i />
            </button>
            <button aria-label="Pengaturan" onClick={() => setSettingsOpen(true)} type="button">
              <Icon name="settings" size={21} />
            </button>
          </div>
        </header>

        <section className="screen-heading">
          <div>
            <span>caturo</span>
            <h2>
              {activeTab === "Laporan"
                ? "Laporan Keuangan"
                : activeTab === "Realita"
                  ? "Reality Check"
                  : activeTab}
            </h2>
          </div>
          <Chip tone={activeTab === "Realita" ? "orange" : activeTab === "Laporan" ? "blue" : "teal"}>
            {copy.tone}
          </Chip>
        </section>

        <div
          key={activeTab}
          className={`screen-content screen-enter ${
            activeTab === "Beranda"
              ? "screen-content--home"
              : activeTab === "Laporan" || activeTab === "Realita"
                ? "screen-content--feature"
                : activeTab === "Asisten"
                  ? "screen-content--chat"
                  : ""
          }`}
        >
          {activeTab === "Beranda" ? (
            <HomeDashboard
              onNotify={notify}
              onOpenSettings={() => setSettingsOpen(true)}
              onOpenTransactions={() => setSheet("transactions")}
              onQuickTransfer={() => openTransaction("manual")}
              transactions={transactions}
            />
          ) : activeTab === "Asisten" ? (
            <AssistantChat onNotify={notify} />
          ) : activeTab === "Laporan" ? (
            <FinancialReport />
          ) : activeTab === "Realita" ? (
            <RealityCheck />
          ) : (
            <>
              <Card className="placeholder-card">
                <EmptyState
                  description={copy.description}
                  icon={<Icon name={tabs.find((tab) => tab.id === activeTab)?.icon ?? "home"} size={30} />}
                  title={copy.title}
                />
                <div className="placeholder-lines" aria-hidden="true">
                  <span />
                  <span />
                  <span />
                </div>
              </Card>
              <div className="foundation-note">
                <span>Fondasi aplikasi</span>
                <strong>Shell & komponen siap digunakan</strong>
              </div>
            </>
          )}
        </div>

        <nav aria-label="Navigasi utama" className="bottom-nav">
          {tabs.slice(0, 2).map((tab) => (
            <button
              aria-current={activeTab === tab.id ? "page" : undefined}
              className={activeTab === tab.id ? "is-active" : ""}
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              type="button"
            >
              <Icon name={tab.icon} size={23} />
              <span>{tab.id}</span>
            </button>
          ))}
          <button
            aria-label="Catat dengan suara"
            className="mic-fab"
            onClick={() => openTransaction("voice")}
            type="button"
          >
            <Icon name="mic" size={29} />
          </button>
          {tabs.slice(2).map((tab) => (
            <button
              aria-current={activeTab === tab.id ? "page" : undefined}
              className={activeTab === tab.id ? "is-active" : ""}
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              type="button"
            >
              <Icon name={tab.icon} size={23} />
              <span>{tab.id}</span>
            </button>
          ))}
        </nav>
        {settingsOpen && <SettingsPanel onClose={() => setSettingsOpen(false)} />}
        {transactionOpen && (
          <TransactionScreen
            initialMode={transactionMode}
            onClose={() => setTransactionOpen(false)}
            onNotify={notify}
            onSave={saveTransaction}
          />
        )}
        {notificationsOpen && <NotificationsScreen onClose={() => setNotificationsOpen(false)} />}
        {toast && (
          <div className="app-toast" role="status">
            <Icon name="sparkles" size={17} />
            <span>{toast}</span>
          </div>
        )}
      </main>

      <BottomSheet
        eyebrow="INBOX"
        onClose={() => setSheet(null)}
        open={sheet === "inbox"}
        title="Inbox"
      >
        <EmptyState
          action={
            <Button
              onClick={() => {
                setSheet(null);
                setNotificationsOpen(true);
              }}
              variant="secondary"
            >
              Lihat Pemberitahuan
            </Button>
          }
          description="Notifikasi penting tentang pencatatan dan usahamu akan muncul di sini."
          icon={<Icon name="inbox" size={28} />}
          title="Belum ada transaksi terdeteksi..."
        />
      </BottomSheet>

      <BottomSheet
        eyebrow="KARTU BISNIS"
        onClose={() => setSheet(null)}
        open={sheet === "card"}
        title="Kartu usaha caturo"
      >
        <Card className="business-card">
          <div className="brand-mark">
            <BrandMark />
          </div>
          <div>
            <span>percobaan</span>
            <strong>Usaha kecil, langkah besar.</strong>
          </div>
        </Card>
        <ListRow
          icon={<Icon name="clock" size={21} />}
          subtitle="Fitur ini hanya contoh tampilan."
          title="Kartu digital segera hadir"
          trailing={<Switch checked={false} label="Aktifkan kartu digital" onChange={() => undefined} />}
        />
      </BottomSheet>

      <BottomSheet
        eyebrow="CATURO"
        onClose={() => setSheet(null)}
        open={sheet === "transactions"}
        title="Semua Transaksi"
      >
        <div className="transactions-list transactions-list--sheet">
          {transactions.map((item) => (
            <div className="tx-row" key={item.id}>
              <span className={`tx-row__icon ${item.amount > 0 ? "is-income" : "is-expense"}`}>
                <Icon name={item.icon} size={21} />
              </span>
              <span className="tx-row__body">
                <strong>{item.name}</strong>
                <small>{item.time}</small>
              </span>
              <span className="tx-row__amount">
                <strong className={item.amount > 0 ? "income-text" : "expense-text"}>
                  {item.amount > 0 ? "+" : "-"}
                  {formatRupiah(item.amount)}
                </strong>
                <small>{item.category}</small>
              </span>
            </div>
          ))}
        </div>
        <Button onClick={() => openTransaction("manual")}>Tambah Transaksi</Button>
      </BottomSheet>
    </div>
  );
}
