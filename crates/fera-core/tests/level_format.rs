//! Formato de fases em texto (ticket #26).

use fera_core::{Level, Surface};

const SAMPLE: &str = "\
# fase de teste
spawn 100 300
segment -200 300 2000 300 ground
segment 400 200 700 200 oneway
checkpoint 900 300
spawner 900 300
cone 500 300
defender 1200 300 100
switch 1500 280
gate 1700 300 1700 100
trophy 600 260
goal 1900 300
";

#[test]
fn parseia_fase_completa() {
    let level = Level::parse(SAMPLE).expect("fase valida");
    assert_eq!(level.spawn.x, 100.0);
    assert_eq!(level.segments.len(), 2);
    assert_eq!(level.segments[1].surface, Surface::OneWay);
    assert_eq!(level.cones.len(), 1);
    assert!(level.defender.is_some());
    assert!(level.gate.is_some());
    assert_eq!(level.trophies.len(), 1);
    assert!(level.goal.is_some());
}

#[test]
fn roundtrip_texto() {
    let level = Level::parse(SAMPLE).expect("fase valida");
    let again = Level::parse(&level.to_text()).expect("roundtrip");
    assert_eq!(again.segments.len(), level.segments.len());
    assert_eq!(again.spawn, level.spawn);
    assert_eq!(again.trophies, level.trophies);
}

#[test]
fn erro_aponta_a_linha() {
    let err = Level::parse("spawn 0 0\nsegment 0 0 10 10 ground\nvoando 1 2\n")
        .expect_err("linha desconhecida");
    assert!(err.contains('3'), "erro com linha: {err}");
    assert!(
        Level::parse("segment 0 0 10 10 ground\n").is_err(),
        "sem spawn"
    );
}

#[test]
fn ato1_carrega_e_valida() {
    let text = include_str!("../../../assets/levels/ato1.txt");
    let level = Level::parse(text).expect("ato1 valido");
    assert_eq!(level.trophies.len(), 12);
    assert!(level.goal.is_some());
    assert!(level.checkpoint.is_some());
}

#[test]
fn trofeu_coleta_e_chegada_dispara() {
    let level = Level::parse(
        "spawn 100 300\nsegment -200 300 2000 300 ground\ntrophy 300 270\ngoal 600 300\n",
    )
    .expect("fase valida");
    let mut world = fera_core::World::new(level);
    let mut finished = false;
    for _ in 0..120 * 4 {
        let events = world
            .step(fera_core::IntentState {
                move_x: 1.0,
                ..Default::default()
            })
            .to_vec();
        finished |= events
            .iter()
            .any(|e| matches!(e, fera_core::Event::Finished));
    }
    assert_eq!(world.trophies_collected(), 1);
    assert!(finished, "cruzar a chegada dispara Finished");
    assert!(world.finished());
}
