# Equation Traffic Light: ahogy a műsorban ment

Így játszották ezt a játékot a The Devil's Plan-ben. A mi változatunk: [szabályoldal](../games/equation-traffic-light.md).
A NamuWiki epizódismertetőiből (gépi fordítás) rögzítve, a saját szavainkkal. A versenyzők
Player A, B …; a betűket minden szakaszban külön osztottuk ki. A **Hiányosságok** felsorolja, mit
hagy nyitva a forrás. Tartalomjegyzék: [On the show](README.md).

## Season 3 (Dead Again), Day 7: final, game 3
- **Név a forrásban:** Equation Traffic Light / „Formula Traffic Light” / „Mathematical Traffic Light”
- **Játékosok:** a 2 döntős
- **Tét:** a döntő eldöntő játéka (előtte egy-egy játékot nyert mindkettő)

### Szabályok a műsorban
- **Titok:** 5 percen belül mindenki épít egy 9 cellás képletet, és privátban leadja.
  - Számjegyek 0-tól 9-ig és + - × ÷ = ^; a jelek többször is használhatók.
  - Igaznak kell lennie, és legalább egy = jelet kell tartalmaznia.
  - Nem megengedett: egymás melletti jelek, 0-val kezdődő számok, rejtett szorzás.
- **Tipp:** 5 percen belül a játékos 9 cellányi számot és jelet ad meg. A tippnek nem kell követnie a titokra vonatkozó szabályokat.
- **Színek**, cellánként, az ellenfél titkához képest:
  - Piros: az a számjegy vagy jel nincs benne.
  - Sárga: benne van, de más helyen.
  - Zöld: jó hely.
  - A titokban lévő darabszámon felüli példányok pirosak; a pontos egyezéseket számolják először zöldnek.
- Ha nincs tipp időben: abban a fordulóban nincsenek színek.
- **Győzelem:** mind a 9 cella zöld. Ha mindketten egyszerre elérik, visszavágó, amíg valaki egyedül nem nyer.

### Hogyan zajlott
G = zöld, Y = sárga, R = piros.

| Forduló | A tippje | Színek | B tippje | Színek |
|---|---|---|---|---|
| 1 | `0×+−÷12^3` | R R Y R R Y Y Y R | `34=5×6+78` | R R Y R Y R R R R |
| 2 | `4^5+78+96` | G Y Y R Y R G R R | `9^21÷−=20` | G Y R Y R R G R Y |
| 3 | `11^2=5+77` | Y R Y G Y G G Y R | `9^1×10=91` | G Y Y Y R G G G G |
| 4 | `47=2^5+15` | mind G | `91^1×0=91` | G G Y R Y G G G G |

- A szándékosan érvénytelen sorral nyitott, hogy egyszerre sok jelet teszteljen.
- B az 1. fordulóban megtudta, hogy a másik titok a 3–8 számjegyek közül egyet sem használ, ez korai előny volt.
- B utolsó tippje nem lehetett igaz egyenlet: a hatványokkal és a műveleti sorrenddel kapcsolatos tévedésen alapult (az igaz titokhoz 9 a nulladikon kell).
- A a játék közben megkérdezte az osztót a műveleti sorrendről.

### Eredmény
- A a 4. fordulóban megfejtette a `47=2^5+15`-öt (B titkát), és nyert. A titka `91×9^0=91` volt.
- A 2:1-re nyerte a döntőt, és bajnok lett; a díj 200 millió won.

### Eltérések a mi változatunktól
- Mindkét játékos egyszerre tippel, és a két színsort egyszerre látják.
- A műveleti sorrend rögzített: ^, utána × ÷, utána + -; minden lépésnek egész számot kell adnia.
- Ha 12 kör után sincs győztes, a játék új titkos egyenletekkel indul újra.
- Egy bot ellen játszol.

### Hiányosságok
- Nem mondják meg, ki tippelt először az egyes fordulókban.
