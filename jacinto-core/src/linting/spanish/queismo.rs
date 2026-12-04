use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// Phrases that require `de` before a following `que`.
static TRIGGER_PHRASES: &[&[&str]] = &[
    &["me", "doy", "cuenta"],
    &["te", "das", "cuenta"],
    &["se", "da", "cuenta"],
    &["nos", "damos", "cuenta"],
    &["os", "dais", "cuenta"],
    &["se", "dan", "cuenta"],
    &["me", "acuerdo"],
    &["te", "acuerdas"],
    &["se", "acuerda"],
    &["nos", "acordamos"],
    &["os", "acordáis"],
    &["se", "acuerdan"],
    &["me", "olvido"],
    &["te", "olvidas"],
    &["se", "olvida"],
    &["nos", "olvidamos"],
    &["os", "olvidáis"],
    &["se", "olvidan"],
    &["tengo", "miedo"],
    &["tienes", "miedo"],
    &["tiene", "miedo"],
    &["tenemos", "miedo"],
    &["tenéis", "miedo"],
    &["tienen", "miedo"],
    &["tengo", "ganas"],
    &["tienes", "ganas"],
    &["tiene", "ganas"],
    &["tenemos", "ganas"],
    &["tenéis", "ganas"],
    &["tienen", "ganas"],
    &["estoy", "seguro"],
    &["estás", "seguro"],
    &["está", "seguro"],
    &["estamos", "seguros"],
    &["estáis", "seguros"],
    &["están", "seguros"],
    &["estoy", "convencido"],
    &["estás", "convencido"],
    &["está", "convencido"],
    &["estamos", "convencidos"],
    &["estáis", "convencidos"],
    &["están", "convencidos"],
    &["a", "pesar"],
    &["en", "vez"],
    &["a", "fin"],
    &["me", "alegro"],
    &["te", "alegras"],
    &["se", "alegra"],
    &["nos", "alegramos"],
    &["os", "alegráis"],
    &["se", "alegran"],
];

/// Flags `queísmo`: a missing `de` before `que` after phrases that require it.
pub struct SpanishQueismo {
    expr: ExprMap<()>,
}

impl Default for SpanishQueismo {
    fn default() -> Self {
        let mut map = ExprMap::default();

        for phrase in TRIGGER_PHRASES {
            map.insert(SequenceExpr::word_seq(phrase).t_ws().t_aco("que"), ());
        }

        Self { expr: map }
    }
}

impl ExprLinter for SpanishQueismo {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        self.expr.lookup(0, matched_tokens, source)?;
        let que = matched_tokens.last()?;

        Some(Lint {
            span: que.span,
            lint_kind: LintKind::Grammar,
            suggestions: vec![Suggestion::replace_with_match_case(
                "de que".chars().collect(),
                que.get_ch(source),
            )],
            message: "Esta construcción requiere `de que` (queísmo).".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Añade `de` en construcciones como `me doy cuenta que` (queísmo)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishQueismo;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_me_doy_cuenta_que() {
        assert_suggestion_result(
            "Me doy cuenta que es tarde.",
            SpanishQueismo::default(),
            "Me doy cuenta de que es tarde.",
        );
    }

    #[test]
    fn corrects_me_acuerdo_que() {
        assert_suggestion_result(
            "Me acuerdo que era joven.",
            SpanishQueismo::default(),
            "Me acuerdo de que era joven.",
        );
    }

    #[test]
    fn corrects_me_olvido_que() {
        assert_suggestion_result(
            "Me olvido que tenía que llamar.",
            SpanishQueismo::default(),
            "Me olvido de que tenía que llamar.",
        );
    }

    #[test]
    fn corrects_tengo_miedo_que() {
        assert_suggestion_result(
            "Tengo miedo que llegue tarde.",
            SpanishQueismo::default(),
            "Tengo miedo de que llegue tarde.",
        );
    }

    #[test]
    fn corrects_tengo_ganas_que() {
        assert_suggestion_result(
            "Tengo ganas que vengas.",
            SpanishQueismo::default(),
            "Tengo ganas de que vengas.",
        );
    }

    #[test]
    fn corrects_estoy_seguro_que() {
        assert_suggestion_result(
            "Estoy seguro que vendrá.",
            SpanishQueismo::default(),
            "Estoy seguro de que vendrá.",
        );
    }

    #[test]
    fn corrects_estamos_convencidos_que() {
        assert_suggestion_result(
            "Estamos convencidos que es así.",
            SpanishQueismo::default(),
            "Estamos convencidos de que es así.",
        );
    }

    #[test]
    fn corrects_a_pesar_que() {
        assert_suggestion_result(
            "A pesar que llueve, salimos.",
            SpanishQueismo::default(),
            "A pesar de que llueve, salimos.",
        );
    }

    #[test]
    fn corrects_en_vez_que() {
        assert_suggestion_result(
            "En vez que estudiar, juega.",
            SpanishQueismo::default(),
            "En vez de que estudiar, juega.",
        );
    }

    #[test]
    fn corrects_a_fin_que() {
        assert_suggestion_result(
            "A fin que lo entiendas.",
            SpanishQueismo::default(),
            "A fin de que lo entiendas.",
        );
    }

    #[test]
    fn corrects_me_alegro_que() {
        assert_suggestion_result(
            "Me alegro que hayas venido.",
            SpanishQueismo::default(),
            "Me alegro de que hayas venido.",
        );
    }

    #[test]
    fn corrects_nos_alegramos_que() {
        assert_suggestion_result(
            "Nos alegramos que estés aquí.",
            SpanishQueismo::default(),
            "Nos alegramos de que estés aquí.",
        );
    }

    #[test]
    fn no_lint_when_de_is_present() {
        assert_lint_count(
            "Me doy cuenta de que es tarde.",
            SpanishQueismo::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_unrelated_que() {
        assert_lint_count("Creo que es tarde.", SpanishQueismo::default(), 0);
    }

    #[test]
    fn no_lint_for_me_alegro_de_que() {
        assert_lint_count(
            "Me alegro de que hayas venido.",
            SpanishQueismo::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_con_tal_que() {
        assert_lint_count("Con tal que vengas.", SpanishQueismo::default(), 0);
    }

    #[test]
    fn no_lint_for_siempre_que() {
        assert_lint_count("Siempre que puedas.", SpanishQueismo::default(), 0);
    }

    #[test]
    fn no_lint_for_desde_que() {
        assert_lint_count("Desde que llegó.", SpanishQueismo::default(), 0);
    }
}
