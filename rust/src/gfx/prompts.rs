//! O que a tela manda apertar, dito pelos botões do controle quando foi dele o último comando.

use std::borrow::Cow;

/// Frases inteiras, que não se traduzem tecla por tecla.
const WHOLE: [(&str, &str); 13] = [
    // A régua da fita na máquina velha.
    ("A<", "<"),
    (">D", ">"),
    (
        "[V] A câmera fica no seu ombro: gire com o mouse ou as setas.",
        "Segure [RS] e a câmera fica no seu ombro: gire com o analógico direito.",
    ),
    (
        "[V] andar de cima   [Z] outra ala   [X] onde estou   [M] guarda",
        "[RB] andar de cima   [< >] outra ala   [X] onde estou   [B] guarda",
    ),
    (
        "[V] andar de baixo   [Z] outra ala   [X] onde estou   [M] guarda",
        "[RB] andar de baixo   [< >] outra ala   [X] onde estou   [B] guarda",
    ),
    ("[A] volta  [D] avança  [Shift] depressa  [E] copia", "[<] volta  [>] avança  [RB] depressa  [A] copia"),
    ("[D] AVANCA >>>", "[>] AVANCA >>>"),
    ("Mouse ou números   [Enter] confirma", "Direcional gira e escolhe   [A] confirma"),
    ("Mouse, números ou setas e [Enter]", "Direcional e [A]"),
    ("Mouse, ou setas e [Enter]", "Direcional e [A]"),
    ("Mouse, ou setas e [Enter]: pegar e ligar", "Direcional e [A]: pegar e ligar"),
    ("Mouse, ou setas e [Enter]: subir", "Direcional e [A]: subir"),
    ("Esc", "B"),
];

/// A tecla, e o botão que faz o mesmo. `Baixo` é o direcional.
const KEYS: [(&str, &str); 10] = [
    ("[E]", "[A]"),
    ("[R]", "[X]"),
    ("[G]", "[LT]"),
    ("[B]", "[View]"),
    ("[M]", "[Baixo]"),
    ("[Q]", "[LB]"),
    ("[V]", "[RS]"),
    ("[Esc]", "[B]"),
    ("[Espaço]", "[RT]"),
    ("Espaço enfaixa", "[RT] enfaixa"),
];

/// O texto como quem tem o controle na mão o lê.
pub fn pad_words(text: &str) -> Cow<'_, str> {
    if let Some((_, pad)) = WHOLE.iter().find(|(keys, _)| *keys == text) {
        return Cow::Borrowed(pad);
    }
    let mut left = text;
    let mut out = String::new();
    let mut changed = false;
    // Numa passada só: o `[B]` que sai de `[Esc]` não vira o da mochila.
    while let Some((at, key, pad)) = KEYS.iter().filter_map(|(key, pad)| left.find(key).map(|at| (at, *key, *pad))).min() {
        out.push_str(&left[..at]);
        out.push_str(pad);
        left = &left[at + key.len()..];
        changed = true;
    }
    if !changed {
        return Cow::Borrowed(text);
    }
    out.push_str(left);
    Cow::Owned(out)
}
