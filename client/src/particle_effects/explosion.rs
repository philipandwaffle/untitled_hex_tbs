use bevy::{
    asset::{Assets, Handle},
    color::{Color, ColorToComponents},
    math::{Vec3, Vec4, primitives::Circle},
    render::mesh::Mesh,
};
use bevy_hanabi::{
    Attribute, ColorBlendMask, ColorBlendMode, ColorOverLifetimeModifier, CpuValue, EffectAsset,
    ExprWriter, Gradient, LinearDragModifier, SetAttributeModifier, SetPositionCircleModifier,
    ShapeDimension, SpawnerSettings, VectorType,
};

pub fn explosion(
    effects: &mut Assets<EffectAsset>,
    meshes: &mut Assets<Mesh>,
) -> Handle<EffectAsset> {
    let writer = ExprWriter::new();

    let mut g = Gradient::new();
    g.add_key(0.0, Color::hsla(60.0, 0.8, 0.8, 0.6).to_srgba().to_vec4());
    g.add_key(0.6, Color::hsla(0.0, 0.8, 0.5, 0.6).to_srgba().to_vec4());
    g.add_key(0.8, Color::hsla(0.0, 0.8, 0.0, 0.9).to_srgba().to_vec4());
    g.add_key(1.0, Vec4::ZERO);

    let init_pos = SetPositionCircleModifier {
        center: writer.lit(Vec3::ZERO).expr(),
        axis: writer.lit(Vec3::Z).expr(),
        radius: writer.lit(1.0).expr(),
        dimension: ShapeDimension::Volume,
    };

    let center = writer.attr(Attribute::POSITION);
    let speed = writer.lit(4.0).uniform(writer.lit(6.0));
    let dir = writer
        .rand(VectorType::VEC3F)
        .mul(writer.lit(2.0))
        .sub(writer.lit(1.0))
        .normalized();
    let init_vel = SetAttributeModifier::new(Attribute::VELOCITY, (center + dir * speed).expr());

    let age = writer.lit(1.0).uniform(writer.lit(2.5));
    let init_lifetime = SetAttributeModifier::new(Attribute::LIFETIME, age.expr());

    let drag = writer.lit(0.2).expr();
    let update_drag = LinearDragModifier::new(drag);

    // Create the effect asset
    let effect = EffectAsset::new(
        1000,
        SpawnerSettings::burst(CpuValue::Single(50.0), CpuValue::Single(0.2)),
        // Move the expression module into the asset
        writer.finish(),
    )
    .mesh(meshes.add(Circle::new(1.0)))
    .init(init_pos)
    .init(init_vel)
    .init(init_lifetime)
    .update(update_drag)
    // Render the particle
    // .update(update_accel)s with a color gradient over their
    // lifetime. This maps the gradient key 0 to the particle spawn
    // time, and the gradient key 1 to the particle death (10s).
    .render(ColorOverLifetimeModifier {
        gradient: g,
        blend: ColorBlendMode::Overwrite,
        mask: ColorBlendMask::RGBA,
    });

    // Insert into the asset system
    return effects.add(effect);
}
