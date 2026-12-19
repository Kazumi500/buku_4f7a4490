// Shared modal for setting the opening balance of a unit cashbook or the central cash.
import { signal, Text, View } from "nsh";
import { call } from "../api";
import { fmtRp, groupMoneyInput, parseMoney } from "../fmt";
import { notify, period, run } from "../state";
import { SANS, MONO } from "../fonts";
import { Btn, C, Field, Modal, R, TInput } from "../ui";

export interface OpeningTarget {
  kind: "unit" | "cash";
  refId: number;
  unitName: string;
  opening: number;
  openingPeriod: string | null;
  openingExplicit: boolean;
}

export default function OpeningModal(props: { target: OpeningTarget; onClose: () => void }) {
  const amount = signal(props.target.openingExplicit ? groupMoneyInput(String(props.target.opening)) : "");
  const periodText = signal(props.target.openingExplicit && props.target.openingPeriod ? props.target.openingPeriod : period());
  const saving = signal(false);

  const save = async () => {
    const p = periodText().trim();
    if (!/^\d{4}-(0[1-9]|1[0-2])$/.test(p)) {
      notify("Periode saldo awal harus format YYYY-MM, misalnya 2026-05.", "err");
      return;
    }
    const amt = parseMoney(amount());
    saving.set(true);
    const res = await run(
      () =>
        call<{ id: number }>("/opening/save", {
          kind: props.target.kind,
          refId: props.target.kind === "unit" ? props.target.refId : 0,
          period: p,
          amount: amt,
        }),
      "Saldo awal tersimpan.",
    );
    saving.set(false);
    if (res) props.onClose();
  };

  return (
    <Modal
      title={props.target.kind === "unit" ? `Saldo awal ${props.target.unitName}` : "Saldo awal kas pusat"}
      subtitle="Saldo awal menjadi titik mulai saldo berjalan. Nilai ini menggantikan saldo awal sebelumnya untuk unit atau pos yang sama dan otomatis dijurnal (Dr Kas, Cr Saldo Awal 3101)."
      onClose={() => props.onClose()}
      width={520}
      testID="opening-modal"
      footer={
        <View style={{ flexDirection: "row", gap: 8 }}>
          <Btn label="Batal" kind="ghost" onPress={() => props.onClose()} testID="opening-cancel" />
          <Btn label="Simpan saldo awal" kind="primary" busy={saving()} disabled={saving()} onPress={save} testID="opening-save" />
        </View>
      }
    >
      <View style={{ flexDirection: "row", gap: 10 }}>
        <Field label="Mulai periode" hint="Format YYYY-MM" width={150}>
          <TInput value={periodText()} onChange={(v) => periodText.set(v)} placeholder="2026-05" mono testID="opening-period" />
        </Field>
        <Field label="Saldo awal (Rp)" hint="Boleh negatif bila kas minus." flex={1}>
          <TInput value={amount()} onChange={(v) => amount.set(v)} placeholder="0" mono numeric format="money" align="right" testID="opening-amount" onSubmit={save} />
        </Field>
      </View>
      <View style={{ backgroundColor: C.secondary(), borderRadius: R() + 1, padding: 10, gap: 4 }}>
        <View style={{ flexDirection: "row", justifyContent: "space-between", gap: 10 }}>
          <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Saldo awal berjalan periode ini</Text>
          <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{fmtRp(props.target.opening)}</Text>
        </View>
        <View style={{ flexDirection: "row", justifyContent: "space-between", gap: 10 }}>
          <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Titik saldo awal tersimpan</Text>
          <Text style={{ fontFamily: MONO, fontSize: 12, color: C.ink() }}>{props.target.openingPeriod || "belum ada (mulai dari nol)"}</Text>
        </View>
        <View style={{ flexDirection: "row", justifyContent: "space-between", gap: 10 }}>
          <Text style={{ fontFamily: SANS, fontSize: 12, color: C.mutedInk() }}>Nilai yang akan disimpan</Text>
          <Text style={{ fontFamily: MONO, fontSize: 12, fontWeight: "500", color: parseMoney(amount()) < 0 ? C.accent() : C.ink() }}>{fmtRp(parseMoney(amount()))}</Text>
        </View>
      </View>
      <Text style={{ fontFamily: SANS, fontSize: 11.5, lineHeight: 17, color: C.mutedInk() }}>
        Bila periode awal sama dengan periode yang sedang dibuka, angka ini menjadi saldo awal eksplisit. Bila periodenya lebih awal, sistem menghitung saldo berjalan dari titik tersebut sampai periode terpilih.
      </Text>
    </Modal>
  );
}
