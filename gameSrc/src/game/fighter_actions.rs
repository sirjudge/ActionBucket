#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FighterAction {
    Jump,
    Grab,
    Shield,
    RollLeft,
    RollRight,
    NormalAttack,
    SpecialAttack,
    Taunt,
    Movement,
    RightStick
}
