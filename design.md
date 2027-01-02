# design

## concept

civilization building game, like freeciv

but fixes all the problems i have with those, eg:

- terrible language loading
- bad normal-hexagon sprite options
- no SI units
- weird looking tech tree
- badly written AI
- lack of good native mapping tools (mapimg isnt very good)
- intimidating UI for beginners

and i want to add a lot of other stuff, eg

- theming the UI (with TOML files)
- community-sourced translations (with Fluent)
- optimize for EASY moddability (eg say embed lua into it?)
- more planets to colonize (each with different terrain)
- politically correct terms (eg. interregnum instead of anarchy, socialism instead of communism)
- more, i will add

## roadmap

- [x] game core
  - [x] hex grid rendering
  - [x] map generation
  - [x] unit pathfinding
  - [x] reworked map rendering
  - [x] unit combat

- [ ] game mechanics
  - [x] unit types
  - [x] cities
    - [x] worklists
    - [x] unit production
  - [ ] border expansion
  - [ ] tech tree system
  - [ ] fog of war

- [ ] 🇵🇱 and extras
  - [ ] in-game tutorial
  - [ ] game saving & loading
  - [ ] menus
  - [ ] custom seed inputs
  - [ ] custom shape inputs
  - [ ] multilingual support
  - [ ] language support
  - [ ] clean UI
  - [ ] themeable UI
  - [ ] distinct and readable sprites (eg use NATO military map symbols for military units)
  - [ ] potential lua modding????!!!??!?!??!?!

- [ ] hard late stuff
  - [ ] map put on a globe when zoomed out
  - [ ] you need to assemble factories and plan out each city, like a mini factory management game per city
  - [ ] play against AI
  - [ ] multiplayer
  - [ ] more planets
  - [ ] make your own maps
