# Black Hole Visual Improvements

## Overview
Significantly enhanced the black hole and accretion disk rendering for a more realistic and visually impressive display.

## Key Improvements

### 1. **Enhanced Color Palette**
- **Temperature-based gradients**: Particles now display realistic temperature colors based on their distance from the black hole
  - Hot core (inner): White-hot, bright yellow-white
  - Warm inner disk: Orange-yellow, orange, red-orange
  - Mid disk: Red-pink, magenta, purple
  - Outer disk: Blue-purple, blue, cyan-blue
- Follows real astrophysics where hotter material near the event horizon emits higher-energy (bluer/whiter) light

### 2. **Improved Particle System**
- **Increased particle count**: From 120 to 200 particles for a denser, more impressive accretion disk
- **Distance-based appearance**: Particles change character glyphs based on their distance
  - Inner disk: Dense characters (█, ▓, ▒, ░, ●)
  - Mid disk: Star-like characters (*, ✦, ✧, ⋆)
  - Outer disk: Subtle dots (·, ˙, `)
- **Brightness and phase**: Each particle has individual brightness and phase for more organic movement

### 3. **Realistic Physics**
- **Keplerian orbital mechanics**: Particles closer to the black hole orbit faster (following Kepler's third law)
- **Accretion dynamics**: Particles gradually spiral inward at 0.992× radius per tick
- **Angular momentum**: Orbital velocity increases as particles approach the event horizon
- **Particle respawning**: Particles that cross the event horizon are "consumed" and respawn at the outer edge

### 4. **Visual Effects**

#### Event Horizon & Photon Sphere
- **Event horizon**: Pure black core at ~18% of max radius
- **Photon sphere**: Dark glow ring at ~22% showing gravitational lensing
- **Inner accretion glow**: Multiple translucent layers creating depth

#### Depth Rendering
- **Particle sorting**: Renders particles back-to-front for proper depth perception
- **Dimming effects**: Particles "behind" the black hole are dimmed and use lighter glyphs
- **Oscillation**: Slight radius oscillation creates organic, pulsing movement

#### Hawking Radiation
- **Sparkle effect**: Subtle blue-white sparkles near the event horizon
- **Animated**: Rotates and pulses every few ticks for dynamic interest

### 5. **Dynamic Animation**
- **Continuous motion**: All particles orbit smoothly
- **Appearance updates**: Particles occasionally update their visual appearance based on current radius
- **Smooth circles**: Increased circle drawing resolution for smoother event horizon and glow rings

## Technical Details

### Constants
```rust
- 200 particles (up from 120)
- Initial radius: 8.0 to 50.0 (optimized range)
- Event horizon: 0.18 × max_radius
- Photon sphere: 0.22 × max_radius
- Accretion rate: 0.992 (0.8% inward per tick)
- Velocity increase: 1.002 (0.2% faster per tick)
```

### Performance
- Optimized particle sorting (only when rendering)
- Efficient HashSet for circle drawing
- No significant performance impact despite increased particle count

## Result
The black hole now features:
- ✨ Realistic temperature-based color gradients
- 🌀 Proper orbital mechanics and accretion dynamics
- 🎨 Multiple visual depth layers
- 💫 Dynamic particle behavior and appearance
- ⚫ Convincing event horizon with gravitational effects
- 🌟 Subtle Hawking radiation animation

The visualization creates a much more impressive and scientifically inspired representation of an active black hole with an accretion disk!
