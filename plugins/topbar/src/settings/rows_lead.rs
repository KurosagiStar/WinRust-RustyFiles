//! Bar settings rows: the optional buttons beside Start (section 3).
use super::*;

pub(super) unsafe fn lead_rows() -> Vec<Row> {
    let mut rows = vec![
        toggle(t!("Корзина на панели", "Recycle Bin button", ar: "زر سلة المحذوفات", ja: "ごみ箱ボタン", pt: "Botão da Lixeira", zh: "回收站按钮", es: "Botón de la Papelera", de: "Papierkorb-Schaltfläche", fr: "Bouton Corbeille", tr: "Geri Dönüşüm Kutusu düğmesi", tw: "資源回收筒按鈕", ko: "휴지통 버튼", uk: "Кошик на панелі"), crate::opt(Opt::RecycleBin) != 0, move || switch(Opt::RecycleBin)),
    ];
    rows.extend(crate::EXTRA.map(|(key, o, _)| toggle(crate::extra_name(key), crate::opt(o) != 0, move || switch(o))));
    rows
}

fn switch(o: Opt) {
    flip(o);
    unsafe { relook(true) };
}
