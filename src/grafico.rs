//! Deterministic SVG: priority bars of the demo trail.
use crate::nucleo::{entrada_demo, orientar};

pub fn grafico_svg() -> String {
    let res = orientar(&entrada_demo()).expect("demo válida");
    let mut s = String::new();
    s.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 460\" role=\"img\" aria-label=\"Decision trail priorities\">\n");
    s.push_str("<rect width=\"760\" height=\"460\" rx=\"24\" fill=\"#0b0f14\"/>\n");
    s.push_str("<text x=\"36\" y=\"52\" fill=\"#eef4f8\" font-family=\"sans-serif\" font-size=\"25\" font-weight=\"700\">ARA 1031 · Biodiversity Guide — trail priorities</text>\n");
    for (i, a) in res.actions.iter().enumerate() {
        let y = 92 + i * 70;
        let w = a.priority * 4;
        s.push_str(&format!(
            "<text x=\"36\" y=\"{}\" fill=\"#a8b6c2\" font-family=\"sans-serif\" font-size=\"18\">{}</text>\n",
            y + 24, a.code
        ));
        s.push_str(&format!(
            "<rect x=\"230\" y=\"{y}\" width=\"400\" height=\"30\" rx=\"15\" fill=\"#ffffff22\"/>\n"
        ));
        s.push_str(&format!(
            "<rect x=\"230\" y=\"{y}\" width=\"{w}\" height=\"30\" rx=\"15\" fill=\"#2dd4bf\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"724\" y=\"{}\" fill=\"#eef4f8\" font-family=\"sans-serif\" font-size=\"20\" font-weight=\"700\" text-anchor=\"end\">{}</text>\n",
            y + 24, a.priority
        ));
    }
    s.push_str("</svg>\n");
    s
}
