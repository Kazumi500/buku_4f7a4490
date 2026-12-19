// Master Data: company identity, units, sales groups, cash positions, expense categories, partners, drivers, employees.
import { signal, Text, View } from "nsh";
import { Button } from "nsh/base";
import { call, type Bootstrap, type Category, type Employee, type GroupInfo, type Partner } from "../api";
import { fmtRp, numText, parseNum, periodOf } from "../fmt";
import { boot, notify, reloadBoot, run } from "../state";
import { MONO, SANS } from "../fonts";
import {
  askConfirm,
  Btn,
  C,
  Card,
  DataTable,
  Field,
  Modal,
  PageTitle,
  Picker,
  Pill,
  R,
  Segmented,
  TInput,
  type Column,
  type Option,
} from "../ui";

type MasterTab = "perusahaan" | "unit" | "grup" | "kas" | "kategori" | "rekanan" | "supir" | "karyawan";
const masterTab = signal<MasterTab>("perusahaan");

const TABS: Option[] = [
  { value: "perusahaan", label: "Perusahaan" },
  { value: "unit", label: "Unit" },
  { value: "grup", label: "Grup penjualan" },
  { value: "kas", label: "Pos kas" },
  { value: "kategori", label: "Kategori biaya" },
  { value: "rekanan", label: "Rekanan" },
  { value: "supir", label: "Supir" },
  { value: "karyawan", label: "Karyawan" },
];

// ---------------- forms ----------------

interface UnitForm { id: number; code: string; name: string; location: string; sort: string; active: boolean }
const unitForm = signal<UnitForm | null>(null);

interface GroupForm { id: number; name: string; unitIds: number[] }
const groupForm = signal<GroupForm | null>(null);

interface PosForm { id: number; name: string; sort: string; active: boolean }
const posForm = signal<PosForm | null>(null);

interface CatForm { id: number; mode: "create" | "rename"; name: string; unitIds: number[] }
const catForm = signal<CatForm | null>(null);

interface PartnerForm { id: number; name: string; isSupplier: boolean; isPembeli: boolean; isKebun: boolean; note: string; active: boolean }
const partnerForm = signal<PartnerForm | null>(null);

interface DriverForm { id: number; name: string; note: string; active: boolean }
const driverForm = signal<DriverForm | null>(null);

interface EmpForm { id: number; name: string; position: string; category: string; base: string; allowance: string; rate: string; sort: string; active: boolean }
const empForm = signal<EmpForm | null>(null);

function currentBoot(): Bootstrap {
  return boot() as Bootstrap;
}

function CompanyTab() {
  const draft = signal(currentBoot().companyName);
  const saveCompany = async () => {
    const name = draft().trim();
    if (!name) {
      notify("Nama perusahaan wajib diisi.", "err");
      return;
    }
    await saveMaster(() => call("/master/company", { name }), "Nama perusahaan tersimpan.");
  };
  const sum = () => {
    const b = boot();
    if (!b) return "";
    return `${b.units.length} unit · ${b.groups.length} grup penjualan · ${b.cashPos.length} pos kas · ${b.categories.length} kategori biaya · ${b.partners.length} rekanan · ${b.drivers.length} supir · ${b.employees.length} karyawan`;
  };
  return (
    <Card title="Identitas perusahaan" subtitle="Satu perusahaan untuk seluruh buku: GAS JAYA. Nama ini tampil di sidebar dan judul laporan.">
      <View style={{ flexDirection: "row", gap: 10, alignItems: "flex-end", flexWrap: "wrap" }}>
        <Field label="Nama perusahaan" flex={1}>
          <TInput value={draft()} onChange={(v) => draft.set(v)} placeholder="GAS JAYA" testID="company-name" onSubmit={saveCompany} />
        </Field>
        <Btn label="Simpan nama" kind="primary" testID="company-save" onPress={saveCompany} />
      </View>
      <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, gap: 3 }}>
        <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk() }}>Ringkasan data</Text>
        <Text style={{ fontFamily: SANS, fontSize: 12.5, lineHeight: 18, color: C.ink() }}>{sum()}</Text>
      </View>
      <Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 17, color: C.mutedInk() }}>
        Akun buku besar dan template dibuat otomatis saat aplikasi pertama dijalankan. Bulan berjalan mengikuti jam komputer ini: {periodOf((boot() && boot()!.today) || "")}.
      </Text>
    </Card>
  );
}

function maxSort(values: number[]): number {
  let m = 0;
  for (const v of values) if (v > m) m = v;
  return m + 1;
}

/** Runs a master-data change, reports it, then refreshes the bootstrap master lists. */
async function saveMaster(work: () => Promise<any>, okText: string): Promise<boolean> {
  const res = await run(work, okText);
  if (res) {
    try {
      await reloadBoot();
    } catch (e: any) {
      notify(e && e.message ? e.message : String(e), "err");
    }
    return true;
  }
  return false;
}

function confirmDelete(title: string, message: string, okLabel: string, work: () => Promise<any>, okText: string) {
  askConfirm({
    title,
    message,
    okLabel,
    danger: true,
    run: () => {
      void saveMaster(work, okText);
    },
  });
}

// ---------------- openers ----------------

function openPartnerEdit(p: Partner) {
  partnerForm.set({ id: p.id, name: p.name, isSupplier: p.isSupplier, isPembeli: p.isPembeli, isKebun: p.isKebun, note: p.note, active: p.active });
}

function openUnitEdit(u: { id: number; code: string; name: string; location: string; sort: number; active: boolean }) {
  unitForm.set({ id: u.id, code: u.code, name: u.name, location: u.location, sort: String(u.sort), active: u.active });
}

function openPosEdit(p: { id: number; name: string; sort: number; active: boolean }) {
  posForm.set({ id: p.id, name: p.name, sort: String(p.sort), active: p.active });
}

function openGroupEdit(g: GroupInfo) {
  groupForm.set({ id: g.id, name: g.name, unitIds: g.unitIds.slice() });
}

function openCatCreate() {
  catForm.set({ id: 0, mode: "create", name: "", unitIds: [] });
}

function openCatRename(c: Category) {
  catForm.set({ id: c.id, mode: "rename", name: c.name, unitIds: c.unitIds.slice() });
}

function openDriverEdit(d: { id: number; name: string; note: string; active: boolean }) {
  driverForm.set({ id: d.id, name: d.name, note: d.note, active: d.active });
}

function openEmpEdit(e: Employee) {
  empForm.set({
    id: e.id,
    name: e.name,
    position: e.position,
    category: e.category,
    base: e.base > 0 ? numText(e.base) : "",
    allowance: e.allowance > 0 ? numText(e.allowance) : "",
    rate: e.rate > 0 ? numText(e.rate) : "",
    sort: String(e.sort),
    active: e.active,
  });
}

// ---------------- shared controls ----------------

function Check(props: { checked: boolean; label: string; onChange: () => void; testID?: string; disabled?: boolean }) {
  return (
    <Button
      onPress={() => {
        if (!props.disabled) props.onChange();
      }}
      disabled={props.disabled}
      testID={props.testID}
      accessibilityLabel={props.label}
      selected={props.checked}
      style={{
        flexDirection: "row",
        alignItems: "center",
        gap: 5,
        paddingHorizontal: 8,
        paddingVertical: 5,
        borderRadius: R() + 1,
        borderWidth: 1,
        borderColor: props.checked ? C.primary() : C.input(),
        backgroundColor: props.checked ? C.primary() : C.card(),
        opacity: props.disabled ? 0.4 : 1,
      }}
      hoverStyle={{ opacity: props.disabled ? 0.4 : 0.85 }}
      activeStyle={{ opacity: 0.7 }}
      focusVisibleStyle={{ outlineWidth: 2, outlineColor: C.accent(), outlineOffset: 1 }}
    >
      <Text style={{ fontFamily: SANS, fontSize: 11.5, fontWeight: "600", color: props.checked ? C.primaryInk() : C.ink() }}>
        {(props.checked ? "\u2713 " : "") + props.label}
      </Text>
    </Button>
  );
}

function ToggleAktif(props: { value: boolean; onChange: (v: boolean) => void; testID?: string }) {
  return (
    <View style={{ flexDirection: "row", gap: 6 }}>
      <Btn label="Aktif" small kind={props.value ? "primary" : "secondary"} selected={props.value} testID={props.testID ? props.testID + "-on" : undefined} onPress={() => props.onChange(true)} />
      <Btn label="Nonaktif" small kind={!props.value ? "primary" : "secondary"} selected={!props.value} testID={props.testID ? props.testID + "-off" : undefined} onPress={() => props.onChange(false)} />
    </View>
  );
}

function statusPill(active: boolean) {
  return <Pill tone={active ? "ok" : "muted"} label={active ? "Aktif" : "Nonaktif"} />;
}

// ---------------- columns ----------------

function makeUnitCols(): Column<{ id: number; code: string; name: string; location: string; sort: number; active: boolean }>[] {
  return [
    { key: "code", label: "Kode", width: 76, mono: true, strong: true, render: (r) => r.code },
    { key: "name", label: "Nama Unit", width: 170, strong: true, render: (r) => r.name },
    { key: "loc", label: "Lokasi / Keterangan", width: 250, tone: "muted", wrap: true, render: (r) => r.location || "-" },
    { key: "sort", label: "Urutan", width: 70, align: "right", mono: true, render: (r) => String(r.sort) },
    { key: "status", label: "Status", width: 84, render: (r) => statusPill(r.active) },
    {
      key: "aksi",
      label: "Aksi",
      width: 128,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`unit-edit-${r.id}`} onPress={() => openUnitEdit(r)} />
          <Btn
            label="Hapus"
            small
            kind="danger"
            testID={`unit-delete-${r.id}`}
            onPress={() =>
              confirmDelete(
                "Hapus unit?",
                `Unit ${r.name} (${r.code}) akan dihapus. Unit yang sudah dipakai transaksi, grup, atau saldo awal tidak bisa dihapus; nonaktifkan saja.`,
                "Hapus unit",
                () => call("/master/unit/delete", { id: r.id }),
                "Unit dihapus.",
              )
            }
          />
        </View>
      ),
    },
  ];
}

function makeGroupCols(): Column<GroupInfo>[] {
  return [
    { key: "name", label: "Nama Grup", width: 200, strong: true, render: (r) => r.name },
    {
      key: "members",
      label: "Unit Anggota",
      width: 330,
      render: (r) => {
        const b = boot();
        const names = r.unitIds.map((id) => {
          const u = b ? b.units.find((x) => x.id === id) : null;
          return u ? u.name : `#${id}`;
        });
        return names.length > 0 ? names.join(" + ") : "-";
      },
    },
    { key: "count", label: "Jumlah", width: 70, align: "right", mono: true, render: (r) => String(r.unitIds.length) },
    {
      key: "aksi",
      label: "Aksi",
      width: 128,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`group-edit-${r.id}`} onPress={() => openGroupEdit(r)} />
          <Btn
            label="Hapus"
            small
            kind="danger"
            testID={`group-delete-${r.id}`}
            onPress={() =>
              confirmDelete(
                "Hapus grup penjualan?",
                `Grup ${r.name} akan dihapus. Grup yang sudah punya penjualan tidak bisa dihapus sebelum penjualannya dihapus.`,
                "Hapus grup",
                () => call("/master/group/delete", { id: r.id }),
                "Grup penjualan dihapus.",
              )
            }
          />
        </View>
      ),
    },
  ];
}

function makePosCols(): Column<{ id: number; name: string; sort: number; active: boolean }>[] {
  return [
    { key: "name", label: "Nama Pos Kas", width: 220, strong: true, render: (r) => r.name },
    { key: "sort", label: "Urutan", width: 70, align: "right", mono: true, render: (r) => String(r.sort) },
    { key: "status", label: "Status", width: 90, render: (r) => statusPill(r.active) },
    {
      key: "aksi",
      label: "Aksi",
      width: 128,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`pos-edit-${r.id}`} onPress={() => openPosEdit(r)} />
          <Btn
            label="Hapus"
            small
            kind="danger"
            testID={`pos-delete-${r.id}`}
            onPress={() =>
              confirmDelete(
                "Hapus pos kas?",
                `Pos kas ${r.name} akan dihapus. Pos yang sudah dipakai transaksi kas tidak bisa dihapus; nonaktifkan saja.`,
                "Hapus pos kas",
                () => call("/master/pos/delete", { id: r.id }),
                "Pos kas dihapus.",
              )
            }
          />
        </View>
      ),
    },
  ];
}

function makePartnerCols(): Column<Partner>[] {
  return [
    { key: "name", label: "Nama Rekanan", width: 180, strong: true, render: (r) => r.name },
    {
      key: "roles",
      label: "Peran",
      width: 250,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4, flexWrap: "wrap" }}>
          <If when={r.isSupplier}>
            <Pill tone="muted" label="Supplier" />
          </If>
          <If when={r.isPembeli}>
            <Pill tone="ok" label="Pembeli" />
          </If>
          <If when={r.isKebun}>
            <Pill tone="warn" label="Kebun" />
          </If>
        </View>
      ),
    },
    { key: "note", label: "Catatan", width: 180, tone: "muted", wrap: true, render: (r) => r.note || "-" },
    { key: "status", label: "Status", width: 84, render: (r) => statusPill(r.active) },
    {
      key: "aksi",
      label: "Aksi",
      width: 128,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`partner-edit-${r.id}`} onPress={() => openPartnerEdit(r)} />
          <Btn
            label="Hapus"
            small
            kind="danger"
            testID={`partner-delete-${r.id}`}
            onPress={() =>
              confirmDelete(
                "Hapus rekanan?",
                `Rekanan ${r.name} akan dihapus. Rekanan yang sudah dipakai penjualan atau buah kebun tidak bisa dihapus; nonaktifkan saja.`,
                "Hapus rekanan",
                () => call("/master/partner/delete", { id: r.id }),
                "Rekanan dihapus.",
              )
            }
          />
        </View>
      ),
    },
  ];
}

function makeDriverCols(): Column<{ id: number; name: string; note: string; active: boolean }>[] {
  return [
    { key: "name", label: "Nama Supir", width: 200, strong: true, render: (r) => r.name },
    { key: "note", label: "Catatan", width: 280, tone: "muted", wrap: true, render: (r) => r.note || "-" },
    { key: "status", label: "Status", width: 90, render: (r) => statusPill(r.active) },
    {
      key: "aksi",
      label: "Aksi",
      width: 128,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`driver-edit-${r.id}`} onPress={() => openDriverEdit(r)} />
          <Btn
            label="Hapus"
            small
            kind="danger"
            testID={`driver-delete-${r.id}`}
            onPress={() =>
              confirmDelete(
                "Hapus supir?",
                `Supir ${r.name} akan dihapus. Supir yang sudah dipakai penjualan tidak bisa dihapus; nonaktifkan saja.`,
                "Hapus supir",
                () => call("/master/driver/delete", { id: r.id }),
                "Supir dihapus.",
              )
            }
          />
        </View>
      ),
    },
  ];
}

function makeEmpCols(): Column<Employee>[] {
  return [
    { key: "name", label: "Nama", width: 140, strong: true, render: (r) => r.name },
    { key: "pos", label: "Jabatan", width: 170, tone: "muted", render: (r) => r.position || "-" },
    { key: "cat", label: "Kategori Gaji", width: 120, render: (r) => r.category || "-" },
    { key: "base", label: "Gaji Pokok", width: 112, align: "right", mono: true, render: (r) => (r.base === 0 ? "-" : fmtRp(r.base)) },
    { key: "allow", label: "Tunjangan", width: 104, align: "right", mono: true, render: (r) => (r.allowance === 0 ? "-" : fmtRp(r.allowance)) },
    { key: "rate", label: "Upah/Jam", width: 94, align: "right", mono: true, render: (r) => (r.rate === 0 ? "-" : fmtRp(r.rate)) },
    { key: "status", label: "Status", width: 84, render: (r) => statusPill(r.active) },
    {
      key: "aksi",
      label: "Aksi",
      width: 128,
      render: (r) => (
        <View style={{ flexDirection: "row", gap: 4 }}>
          <Btn label="Ubah" small kind="secondary" testID={`emp-edit-${r.id}`} onPress={() => openEmpEdit(r)} />
          <Btn
            label="Hapus"
            small
            kind="danger"
            testID={`emp-delete-${r.id}`}
            onPress={() =>
              confirmDelete(
                "Hapus karyawan?",
                `Karyawan ${r.name} akan dihapus dari master. Rekap gaji yang sudah tersimpan tidak ikut terhapus.`,
                "Hapus karyawan",
                () => call("/master/employee/delete", { id: r.id }),
                "Karyawan dihapus.",
              )
            }
          />
        </View>
      ),
    },
  ];
}

// ---------------- modals ----------------

function UnitModal() {
  const saving = signal(false);
  const f = () => unitForm()!;
  const set = (patch: Partial<UnitForm>) => unitForm.update((old) => (old ? { ...old, ...patch } : old));
  const save = async () => {
    if (!unitForm()) return;
    saving.set(true);
    const ok = await saveMaster(
      () =>
        call("/master/unit/save", {
          id: f().id,
          code: f().code,
          name: f().name,
          location: f().location,
          sort: parseNum(f().sort),
          active: f().active,
        }),
      "Unit tersimpan.",
    );
    saving.set(false);
    if (ok) unitForm.set(null);
  };
  return (
    <If when={unitForm()}>
      <Modal
        title={f().id > 0 ? "Ubah unit" : "Tambah unit"}
        subtitle="Unit adalah tempat timbangan atau kebun dengan buku kas harian sendiri, misalnya KM 6 atau KP. BONE."
        onClose={() => unitForm.set(null)}
        width={560}
        testID="unit-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => unitForm.set(null)} testID="unit-cancel" />
            <Btn label="Simpan unit" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="unit-save" />
          </View>
        }
      >
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Kode unit" hint="Singkatan unik, contoh KM6." width={130}>
            <TInput value={f().code} onChange={(v) => set({ code: v })} placeholder="KM6" mono testID="unit-code" />
          </Field>
          <Field label="Nama unit" flex={1}>
            <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Contoh: KM 6" testID="unit-name" />
          </Field>
          <Field label="Urutan" width={84}>
            <TInput value={f().sort} onChange={(v) => set({ sort: v })} placeholder="1" mono numeric align="right" testID="unit-sort" />
          </Field>
        </View>
        <Field label="Lokasi / keterangan">
          <TInput value={f().location} onChange={(v) => set({ location: v })} placeholder="Contoh: Timbangan utama" testID="unit-location" />
        </Field>
        <Field label="Status">
          <ToggleAktif value={f().active} onChange={(v) => set({ active: v })} testID="unit-active" />
        </Field>
      </Modal>
    </If>
  );
}

function GroupModal() {
  const saving = signal(false);
  const f = () => groupForm()!;
  const set = (patch: Partial<GroupForm>) => groupForm.update((old) => (old ? { ...old, ...patch } : old));
  const belongsOther = (unitId: number) => {
    const b = boot();
    if (!b) return "";
    const g = b.groups.find((x) => x.id !== f().id && x.unitIds.includes(unitId));
    return g ? g.name : "";
  };
  const toggle = (unitId: number) => {
    const has = f().unitIds.includes(unitId);
    set({ unitIds: has ? f().unitIds.filter((x) => x !== unitId) : [...f().unitIds, unitId] });
  };
  const save = async () => {
    if (!groupForm()) return;
    saving.set(true);
    const ok = await saveMaster(() => call("/master/group/save", { id: f().id, name: f().name, unitIds: f().unitIds }), "Grup penjualan tersimpan.");
    saving.set(false);
    if (ok) groupForm.set(null);
  };
  return (
    <If when={groupForm()}>
      <Modal
        title={f().id > 0 ? "Ubah grup penjualan" : "Tambah grup penjualan"}
        subtitle="Grup menggabungkan beberapa unit sebagai satu lingkup penjualan dan perhitungan laba. Satu unit hanya boleh berada di satu grup."
        onClose={() => groupForm.set(null)}
        width={560}
        testID="group-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => groupForm.set(null)} testID="group-cancel" />
            <Btn label="Simpan grup" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="group-save" />
          </View>
        }
      >
        <Field label="Nama grup">
          <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Contoh: SBR C + KP. BONE" testID="group-name" />
        </Field>
        <Field label="Unit anggota" hint="Pilih minimal satu unit. Unit yang sudah punya penjualan satuan ditolak sampai penjualannya dihapus.">
          <View style={{ flexDirection: "row", gap: 6, flexWrap: "wrap" }}>
            <Each of={boot()?.units || []} key={(u) => u.id}>
              {(u) => {
                const other = belongsOther(u().id);
                return (
                  <View style={{ gap: 2 }}>
                    <Check
                      checked={f().unitIds.includes(u().id)}
                      disabled={!!other}
                      label={u().name}
                      testID={`group-unit-${u().id}`}
                      onChange={() => toggle(u().id)}
                    />
                    <If when={!!other}>
                      <Text style={{ fontFamily: SANS, fontSize: 10, color: C.mutedInk() }}>{`Di grup ${other}`}</Text>
                    </If>
                  </View>
                );
              }}
            </Each>
          </View>
        </Field>
        <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, gap: 3 }}>
          <Text style={{ fontFamily: SANS, fontSize: 10.5, fontWeight: "600", letterSpacing: 0.6, textTransform: "uppercase", color: C.mutedInk() }}>Anggota terpilih</Text>
          <Text style={{ fontFamily: SANS, fontSize: 12.5, color: C.ink() }}>
            {f().unitIds.length === 0
              ? "Belum ada unit dipilih."
              : f().unitIds
                  .map((id) => {
                    const b = boot();
                    const u = b ? b.units.find((x) => x.id === id) : null;
                    return u ? u.name : `#${id}`;
                  })
                  .join(" + ")}
          </Text>
        </View>
      </Modal>
    </If>
  );
}

function PosModal() {
  const saving = signal(false);
  const f = () => posForm()!;
  const set = (patch: Partial<PosForm>) => posForm.update((old) => (old ? { ...old, ...patch } : old));
  const save = async () => {
    if (!posForm()) return;
    saving.set(true);
    const ok = await saveMaster(() => call("/master/pos/save", { id: f().id, name: f().name, sort: parseNum(f().sort), active: f().active }), "Pos kas tersimpan.");
    saving.set(false);
    if (ok) posForm.set(null);
  };
  return (
    <If when={posForm()}>
      <Modal
        title={f().id > 0 ? "Ubah pos kas" : "Tambah pos kas"}
        subtitle="Pos kas mengelompokkan uang masuk dan keluar di kas pusat, misalnya PABRIK GAS, CV. AZKA, atau TIMBANGAN."
        onClose={() => posForm.set(null)}
        width={520}
        testID="pos-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => posForm.set(null)} testID="pos-cancel" />
            <Btn label="Simpan pos" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="pos-save" />
          </View>
        }
      >
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Nama pos kas" flex={1}>
            <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Contoh: PABRIK GAS" testID="pos-name" />
          </Field>
          <Field label="Urutan" width={90}>
            <TInput value={f().sort} onChange={(v) => set({ sort: v })} placeholder="1" mono numeric align="right" testID="pos-sort" />
          </Field>
        </View>
        <Field label="Status">
          <ToggleAktif value={f().active} onChange={(v) => set({ active: v })} testID="pos-active" />
        </Field>
      </Modal>
    </If>
  );
}

function CatModal() {
  const saving = signal(false);
  const f = () => catForm()!;
  const set = (patch: Partial<CatForm>) => catForm.update((old) => (old ? { ...old, ...patch } : old));
  const toggle = (unitId: number) => {
    const has = f().unitIds.includes(unitId);
    set({ unitIds: has ? f().unitIds.filter((x) => x !== unitId) : [...f().unitIds, unitId] });
  };
  const save = async () => {
    if (!catForm()) return;
    saving.set(true);
    let ok = false;
    if (f().mode === "rename") {
      ok = await saveMaster(() => call("/master/category/rename", { id: f().id, name: f().name }), "Nama kategori diperbarui.");
    } else {
      ok = await saveMaster(() => call("/master/category/create", { name: f().name, unitIds: f().unitIds }), "Kategori biaya ditambahkan.");
    }
    saving.set(false);
    if (ok) catForm.set(null);
  };
  return (
    <If when={catForm()}>
      <Modal
        title={f().mode === "rename" ? "Ubah nama kategori biaya" : "Tambah kategori biaya"}
        subtitle="Setiap kategori biaya memiliki akun beban sendiri (61xx) sehingga jurnal otomatis tetap terpisah per jenis biaya."
        onClose={() => catForm.set(null)}
        width={540}
        testID="cat-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => catForm.set(null)} testID="cat-cancel" />
            <Btn label={f().mode === "rename" ? "Simpan nama" : "Simpan kategori"} kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="cat-save" />
          </View>
        }
      >
        <Field label="Nama kategori" hint="Nama akan ditulis kapital, contoh: SEWA MOBIL.">
          <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Nama kategori biaya" testID="cat-name" autoFocus />
        </Field>
        <If when={f().mode === "create"}>
          <Field label="Dipakai di unit" hint="Pilih unit yang memakai kategori ini. Pemetaan bisa diubah lagi lewat tabel kategori.">
            <View style={{ flexDirection: "row", gap: 6, flexWrap: "wrap" }}>
              <Each of={boot()?.units || []} key={(u) => u.id}>
                {(u) => <Check checked={f().unitIds.includes(u().id)} label={u().name} testID={`cat-new-unit-${u().id}`} onChange={() => toggle(u().id)} />}
              </Each>
            </View>
          </Field>
        </If>
      </Modal>
    </If>
  );
}

function PartnerModal() {
  const saving = signal(false);
  const f = () => partnerForm()!;
  const set = (patch: Partial<PartnerForm>) => partnerForm.update((old) => (old ? { ...old, ...patch } : old));
  const save = async () => {
    if (!partnerForm()) return;
    saving.set(true);
    const ok = await saveMaster(
      () =>
        call("/master/partner/save", {
          id: f().id,
          name: f().name,
          isSupplier: f().isSupplier,
          isPembeli: f().isPembeli,
          isKebun: f().isKebun,
          note: f().note,
          active: f().active,
        }),
      "Rekanan tersimpan.",
    );
    saving.set(false);
    if (ok) partnerForm.set(null);
  };
  return (
    <If when={partnerForm()}>
      <Modal
        title={f().id > 0 ? "Ubah rekanan" : "Tambah rekanan"}
        subtitle="Rekanan bisa berperan sebagai supplier, pembeli (SPB), kebun, atau lebih dari satu peran sekaligus."
        onClose={() => partnerForm.set(null)}
        width={560}
        testID="partner-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => partnerForm.set(null)} testID="partner-cancel" />
            <Btn label="Simpan rekanan" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="partner-save" />
          </View>
        }
      >
        <Field label="Nama rekanan">
          <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Nama perusahaan atau kebun" testID="partner-name" />
        </Field>
        <Field label="Peran" hint="Pilih minimal satu peran.">
          <View style={{ flexDirection: "row", gap: 6, flexWrap: "wrap" }}>
            <Check checked={f().isSupplier} label="Supplier" testID="partner-role-supplier" onChange={() => set({ isSupplier: !f().isSupplier })} />
            <Check checked={f().isPembeli} label="Pembeli (SPB)" testID="partner-role-pembeli" onChange={() => set({ isPembeli: !f().isPembeli })} />
            <Check checked={f().isKebun} label="Kebun" testID="partner-role-kebun" onChange={() => set({ isKebun: !f().isKebun })} />
          </View>
        </Field>
        <Field label="Catatan">
          <TInput value={f().note} onChange={(v) => set({ note: v })} placeholder="Opsional, misalnya alamat atau PIC" testID="partner-note" />
        </Field>
        <Field label="Status">
          <ToggleAktif value={f().active} onChange={(v) => set({ active: v })} testID="partner-active" />
        </Field>
      </Modal>
    </If>
  );
}

function DriverModal() {
  const saving = signal(false);
  const f = () => driverForm()!;
  const set = (patch: Partial<DriverForm>) => driverForm.update((old) => (old ? { ...old, ...patch } : old));
  const save = async () => {
    if (!driverForm()) return;
    saving.set(true);
    const ok = await saveMaster(() => call("/master/driver/save", { id: f().id, name: f().name, note: f().note, active: f().active }), "Supir tersimpan.");
    saving.set(false);
    if (ok) driverForm.set(null);
  };
  return (
    <If when={driverForm()}>
      <Modal
        title={f().id > 0 ? "Ubah supir" : "Tambah supir"}
        subtitle="Nama supir dipakai di catatan penjualan TBS dan laporan ekspor."
        onClose={() => driverForm.set(null)}
        width={500}
        testID="driver-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => driverForm.set(null)} testID="driver-cancel" />
            <Btn label="Simpan supir" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="driver-save" />
          </View>
        }
      >
        <Field label="Nama supir">
          <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Nama supir" testID="driver-name" />
        </Field>
        <Field label="Catatan">
          <TInput value={f().note} onChange={(v) => set({ note: v })} placeholder="Opsional, misalnya nomor truk" testID="driver-note" />
        </Field>
        <Field label="Status">
          <ToggleAktif value={f().active} onChange={(v) => set({ active: v })} testID="driver-active" />
        </Field>
      </Modal>
    </If>
  );
}

function empCategoryOptions(): Option[] {
  const b = boot();
  const out: Option[] = [];
  const seen = new Set<string>();
  const add = (raw: string) => {
    const c = (raw || "").trim().toUpperCase();
    if (c && !seen.has(c)) {
      seen.add(c);
      out.push({ value: c, label: c });
    }
  };
  if (b) for (const c of b.payrollCategories) add(c);
  const form = empForm();
  if (form) add(form.category);
  return out;
}

function EmpModal() {
  const saving = signal(false);
  const f = () => empForm()!;
  const set = (patch: Partial<EmpForm>) => empForm.update((old) => (old ? { ...old, ...patch } : old));
  const save = async () => {
    if (!empForm()) return;
    saving.set(true);
    const ok = await saveMaster(
      () =>
        call("/master/employee/save", {
          id: f().id,
          name: f().name,
          position: f().position,
          category: f().category,
          base: parseNum(f().base),
          allowance: parseNum(f().allowance),
          rate: parseNum(f().rate),
          sort: parseNum(f().sort),
          active: f().active,
        }),
      "Karyawan tersimpan.",
    );
    saving.set(false);
    if (ok) empForm.set(null);
  };
  return (
    <If when={empForm()}>
      <Modal
        title={f().id > 0 ? "Ubah karyawan" : "Tambah karyawan"}
        subtitle="Data karyawan menjadi pilihan cepat saat mengisi rekap gaji: nama, jabatan, kategori, gaji pokok, tunjangan, dan upah per jam."
        onClose={() => empForm.set(null)}
        width={600}
        testID="emp-modal"
        footer={
          <View style={{ flexDirection: "row", gap: 8 }}>
            <Btn label="Batal" kind="ghost" onPress={() => empForm.set(null)} testID="emp-cancel" />
            <Btn label="Simpan karyawan" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="emp-save" />
          </View>
        }
      >
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Nama karyawan" flex={1}>
            <TInput value={f().name} onChange={(v) => set({ name: v })} placeholder="Nama lengkap" testID="emp-name" />
          </Field>
          <Field label="Jabatan" flex={1}>
            <TInput value={f().position} onChange={(v) => set({ position: v })} placeholder="Contoh: Operator" testID="emp-position" />
          </Field>
        </View>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Kategori gaji" flex={1}>
            <Picker value={f().category || null} options={empCategoryOptions()} onChange={(v) => set({ category: v })} placeholder="Pilih kategori" title="Pilih kategori gaji" testID="emp-category" />
          </Field>
          <Field label="Urutan" width={84}>
            <TInput value={f().sort} onChange={(v) => set({ sort: v })} placeholder="1" mono numeric align="right" testID="emp-sort" />
          </Field>
        </View>
        <View style={{ flexDirection: "row", gap: 10 }}>
          <Field label="Gaji pokok (Rp)" flex={1}>
            <TInput value={f().base} onChange={(v) => set({ base: v })} placeholder="0" mono numeric format="money" align="right" testID="emp-base" />
          </Field>
          <Field label="Tunjangan (Rp)" flex={1}>
            <TInput value={f().allowance} onChange={(v) => set({ allowance: v })} placeholder="0" mono numeric format="money" align="right" testID="emp-allowance" />
          </Field>
          <Field label="Upah per jam (Rp)" flex={1}>
            <TInput value={f().rate} onChange={(v) => set({ rate: v })} placeholder="0" mono numeric format="money" align="right" testID="emp-rate" />
          </Field>
        </View>
        <Field label="Status">
          <ToggleAktif value={f().active} onChange={(v) => set({ active: v })} testID="emp-active" />
        </Field>
      </Modal>
    </If>
  );
}

// ---------------- page ----------------

export default function Master() {
  const b = () => boot();

  /** Categories currently attached to one unit, in master order. */
  const unitCatIds = (unitId: number): number[] => {
    const bb = boot();
    if (!bb) return [];
    return bb.categories.filter((c) => c.unitIds.includes(unitId)).map((c) => c.id);
  };

  const toggleCatUnit = async (catId: number, unitId: number, on: boolean) => {
    const cur = unitCatIds(unitId);
    const next = on ? (cur.includes(catId) ? cur : [...cur, catId]) : cur.filter((id) => id !== catId);
    await saveMaster(() => call("/master/category/unit-set", { unitId, categoryIds: next }), "Pemetaan kategori per unit diperbarui.");
  };

  const deleteCategory = (c: Category) => {
    confirmDelete(
      "Hapus kategori biaya?",
      `Kategori ${c.name} akan dihapus beserta pemetaannya di semua unit. Kategori yang sudah dipakai transaksi harian atau biaya bulanan tidak bisa dihapus.`,
      "Hapus kategori",
      () => call("/master/category/delete", { id: c.id }),
      "Kategori biaya dihapus.",
    );
  };

  const tab = () => masterTab();

  return (
    <View style={{ gap: 16 }}>
      <PageTitle kicker="Data" title="Master Data" subtitle="Data induk perusahaan GAS JAYA: unit, grup penjualan, pos kas, kategori biaya beserta pemetaan per unit, rekanan, supir, dan karyawan." />
      <Segmented value={tab()} options={TABS} onChange={(v) => masterTab.set(v as MasterTab)} testIDPrefix="master-tab" />

      <If when={b()}>
        <View style={{ gap: 14 }}>
          <If when={tab() === "perusahaan"}>
            <CompanyTab />
          </If>

          <If when={tab() === "unit"}>
            <Card
              title="Unit timbangan & kebun"
              subtitle="Setiap unit punya buku kas harian sendiri. Unit yang sudah dipakai transaksi tidak bisa dihapus; nonaktifkan agar tidak muncul di pilihan."
              actions={
                <Btn
                  label="Tambah unit"
                  kind="primary"
                  small
                  testID="unit-add"
                  onPress={() => unitForm.set({ id: 0, code: "", name: "", location: "", sort: String(maxSort(b()!.units.map((u) => u.sort))), active: true })}
                />
              }
            >
              <DataTable columns={makeUnitCols()} rows={b()!.units} rowKey={(r) => r.id} empty="Belum ada unit." testID="unit-table" />
            </Card>
          </If>

          <If when={tab() === "grup"}>
            <Card
              title="Grup penjualan"
              subtitle="Grup adalah lingkup penjualan gabungan beberapa unit, misalnya SBR C + KP. BONE yang berisi KP. BONE dan SAMBERA C."
              actions={<Btn label="Tambah grup" kind="primary" small testID="group-add" onPress={() => groupForm.set({ id: 0, name: "", unitIds: [] })} />}
            >
              <DataTable columns={makeGroupCols()} rows={b()!.groups} rowKey={(r) => r.id} empty="Belum ada grup penjualan. Unit yang tidak masuk grup dijual sebagai unit tunggal." testID="group-table" />
            </Card>
          </If>

          <If when={tab() === "kas"}>
            <Card
              title="Pos kas"
              subtitle="Pos kas dipakai untuk mengelompokkan dana masuk dan pengeluaran di halaman Kas Pusat."
              actions={
                <Btn
                  label="Tambah pos"
                  kind="primary"
                  small
                  testID="pos-add"
                  onPress={() => posForm.set({ id: 0, name: "", sort: String(maxSort(b()!.cashPos.map((p) => p.sort))), active: true })}
                />
              }
            >
              <DataTable columns={makePosCols()} rows={b()!.cashPos} rowKey={(r) => r.id} empty="Belum ada pos kas." testID="pos-table" />
            </Card>
          </If>

          <If when={tab() === "kategori"}>
            <Card
              title="Kategori biaya & pemetaan unit"
              subtitle="Tombol unit di tiap baris menunjukkan kategori mana yang aktif untuk unit tersebut. Kategori yang sudah dipakai data sebuah unit tidak bisa dilepas dari unit itu."
              actions={<Btn label="Tambah kategori" kind="primary" small testID="cat-add" onPress={() => openCatCreate()} />}
            >
              <If when={b()!.units.length === 0} else={<Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 17, color: C.mutedInk() }}>Klik tombol nama unit untuk mengaktifkan atau menonaktifkan kategori biaya pada unit tersebut.</Text>}>
                <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Belum ada unit. Tambahkan unit terlebih dahulu agar kategori bisa dipetakan.</Text>
              </If>
              <Each of={b()!.categories} key={(c) => c.id}>
                {(c) => (
                  <View style={{ flexDirection: "row", alignItems: "center", gap: 10, paddingVertical: 7, borderBottomWidth: 1, borderBottomColor: C.border(), flexWrap: "wrap" }}>
                    <Text style={{ width: 164, fontFamily: SANS, fontSize: 12.5, fontWeight: "600", color: C.ink() }} testID={`cat-row-${c().id}`}>{c().name}</Text>
                    <View style={{ flex: 1, flexDirection: "row", gap: 6, flexWrap: "wrap", minWidth: 260 }}>
                      <Each of={b()!.units} key={(u) => u.id}>
                        {(u) => (
                          <Check
                            checked={c().unitIds.includes(u().id)}
                            label={u().name}
                            testID={`cat-unit-${c().id}-${u().id}`}
                            onChange={() => toggleCatUnit(c().id, u().id, !c().unitIds.includes(u().id))}
                          />
                        )}
                      </Each>
                    </View>
                    <View style={{ flexDirection: "row", gap: 4 }}>
                      <Btn label="Ubah nama" small kind="secondary" testID={`cat-rename-${c().id}`} onPress={() => openCatRename(c())} />
                      <Btn label="Hapus" small kind="danger" testID={`cat-delete-${c().id}`} onPress={() => deleteCategory(c())} />
                    </View>
                  </View>
                )}
              </Each>
            </Card>
          </If>

          <If when={tab() === "rekanan"}>
            <Card
              title="Rekanan"
              subtitle="Supplier, pembeli (SPB), dan kebun. Peran menentukan di mana rekanan muncul saat mencatat penjualan TBS dan pembelian buah kebun."
              actions={
                <Btn
                  label="Tambah rekanan"
                  kind="primary"
                  small
                  testID="partner-add"
                  onPress={() => partnerForm.set({ id: 0, name: "", isSupplier: false, isPembeli: false, isKebun: false, note: "", active: true })}
                />
              }
            >
              <DataTable columns={makePartnerCols()} rows={b()!.partners} rowKey={(r) => r.id} empty="Belum ada rekanan." testID="partner-table" />
            </Card>
          </If>

          <If when={tab() === "supir"}>
            <Card
              title="Supir"
              subtitle="Daftar supir pengangkut TBS untuk dicatat pada penjualan."
              actions={<Btn label="Tambah supir" kind="primary" small testID="driver-add" onPress={() => driverForm.set({ id: 0, name: "", note: "", active: true })} />}
            >
              <DataTable columns={makeDriverCols()} rows={b()!.drivers} rowKey={(r) => r.id} empty="Belum ada supir." testID="driver-table" />
            </Card>
          </If>

          <If when={tab() === "karyawan"}>
            <Card
              title="Karyawan"
              subtitle="Master karyawan untuk pilihan cepat di rekap gaji. Gaji pokok, tunjangan, dan upah per jam menjadi nilai awal saat menambah data gaji."
              actions={
                <Btn
                  label="Tambah karyawan"
                  kind="primary"
                  small
                  testID="emp-add"
                  onPress={() =>
                    empForm.set({
                      id: 0,
                      name: "",
                      position: "",
                      category: "",
                      base: "",
                      allowance: "",
                      rate: "",
                      sort: String(maxSort(b()!.employees.map((e) => e.sort))),
                      active: true,
                    })
                  }
                />
              }
            >
              <DataTable columns={makeEmpCols()} rows={b()!.employees} rowKey={(r) => r.id} empty="Belum ada karyawan di master." testID="emp-table" />
            </Card>
          </If>
        </View>
      </If>

      <UnitModal />
      <GroupModal />
      <PosModal />
      <CatModal />
      <PartnerModal />
      <DriverModal />
      <EmpModal />
    </View>
  );
}
