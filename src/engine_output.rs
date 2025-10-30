use crate::engine_eval::EngineEval;
use std::fmt;

/// Represents the total output from the engine in regards to one specific position.
/// Contains the engine's score evaluation of the position as well as its
/// determined best move.
#[derive(Debug)]
pub struct EngineOutput {
    eval: EngineEval,
    best_move: String,
    pondered_move: Option<String>,
    depth: u32,
}

/// Represents a single principal variation (PV) line from the engine.
/// When MultiPV is enabled, the engine outputs multiple candidate moves.
#[derive(Debug, Clone)]
pub struct PvLine {
    /// The rank of this PV (1 = best, 2 = second best, etc.)
    multipv_rank: usize,
    /// The evaluation score for this line
    eval: EngineEval,
    /// The sequence of moves in this principal variation
    moves: Vec<String>,
    /// The depth to which this line was calculated
    depth: u32,
}

impl PvLine {
    #[must_use]
    pub fn new(multipv_rank: usize, eval: EngineEval, moves: Vec<String>, depth: u32) -> Self {
        Self { multipv_rank, eval, moves, depth }
    }

    #[must_use]
    pub fn multipv_rank(&self) -> usize {
        self.multipv_rank
    }

    #[must_use]
    pub fn eval(&self) -> EngineEval {
        self.eval
    }

    #[must_use]
    pub fn moves(&self) -> &Vec<String> {
        &self.moves
    }

    #[must_use]
    pub fn first_move(&self) -> Option<&String> {
        self.moves.first()
    }

    #[must_use]
    pub fn depth(&self) -> u32 {
        self.depth
    }
}

/// Represents the output from the engine when MultiPV is enabled.
/// Contains multiple principal variations with their evaluations.
#[derive(Debug)]
pub struct MultiPvOutput {
    /// All principal variation lines, ordered by rank (best to worst)
    pv_lines: Vec<PvLine>,
    /// The best move chosen by the engine
    best_move: String,
    /// The move the engine pondered
    pondered_move: Option<String>,
}

impl MultiPvOutput {
    #[must_use]
    pub fn new(pv_lines: Vec<PvLine>, best_move: String, pondered_move: Option<String>) -> Self {
        Self { pv_lines, best_move, pondered_move }
    }

    #[must_use]
    pub fn pv_lines(&self) -> &Vec<PvLine> {
        &self.pv_lines
    }

    #[must_use]
    pub fn best_move(&self) -> &String {
        &self.best_move
    }

    #[must_use]
    pub fn pondered_move(&self) -> &Option<String> {
        &self.pondered_move
    }

    #[must_use]
    pub fn best_pv(&self) -> Option<&PvLine> {
        self.pv_lines.first()
    }
}

impl EngineOutput {

    #[must_use]
    pub fn new(eval: EngineEval, best_move: String, pondered_move: Option<String>, depth: u32) -> Self {
        Self { eval, best_move, pondered_move, depth }
    }

    /// Returns [`EngineEval`], a struct representing the engine's
    /// evaluation of the position.
    #[must_use]
    pub fn eval(&self) -> EngineEval {
        self.eval
    }

    /// Returns a string descriptor of the engine's outputted best move.
    /// Given in long UCI algebraic notation (e.g., `"e2e4"`.)
    #[must_use]
    pub fn best_move(&self) -> &String {
        &self.best_move
    }

    /// Returns a string descriptor of the move that the engine had
    /// pondered most. Given in long UCI algebraic notation (e.g., `"e7e5"`.)
    /// 
    /// May be [`None`], if the engine did not output a pondered move.
    #[must_use]
    pub fn pondered_move(&self) -> &Option<String> {
        &self.pondered_move
    }

    /// Returns the depth that the engine had gone to when calculating and upon
    /// returning this output.
    #[must_use]
    pub fn depth(&self) -> u32 {
        self.depth
    }
}

impl fmt::Display for EngineOutput {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.eval.to_string() + "_" + &self.best_move.to_string())
    }
}