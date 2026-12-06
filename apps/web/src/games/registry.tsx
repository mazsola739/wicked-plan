// Every game's screen, by game id. Each screen lives in its own file
// (apps/web/src/games/<PascalName>.tsx, default export), except the six first games (QuizGames.tsx, BoardGames.tsx).

// Each screen is loaded on demand (its own chunk), when its card comes into view or the game opens,
// so the page starts without the code of all sixty games.

import { type ComponentType, lazy } from 'react';
import type { ScreenProps } from './common';

type Screen = ComponentType<ScreenProps>;
const screen = (load: () => Promise<{ default: Screen }>) => lazy(load);
const named = (load: () => Promise<Record<string, unknown>>, name: string) =>
  lazy(() => load().then((m) => ({ default: m[name] as Screen })));

export const SCREENS: Record<string, ComponentType<ScreenProps>> = {
  'count-the-cubes': named(() => import('./QuizGames'), 'CubesGame'),
  'count-the-rectangles': named(() => import('./QuizGames'), 'RectanglesGame'),
  'equation-target': named(() => import('./QuizGames'), 'EquationGame'),
  hexagon: named(() => import('./BoardGames'), 'HexagonGame'),
  'knights-tour': named(() => import('./BoardGames'), 'KnightGame'),
  'magic-square': named(() => import('./BoardGames'), 'MagicGame'),
  'rules-race': screen(() => import('./RulesRace')),
  'animal-tile-auction': screen(() => import('./AnimalTileAuction')),
  'equation-hi-lo': screen(() => import('./EquationHiLo')),
  'colour-count-bluff': screen(() => import('./ColourCountBluff')),
  'hidden-rules-race': screen(() => import('./HiddenRulesRace')),
  'virus-game': screen(() => import('./VirusGame')),
  'either-or': screen(() => import('./EitherOr')),
  'thieves-and-cops': screen(() => import('./ThievesAndCops')),
  'secret-number': screen(() => import('./SecretNumber')),
  'monster-alliance': screen(() => import('./MonsterAlliance')),
  'mystery-stock-market': screen(() => import('./MysteryStockMarket')),
  'polyomino-territory': screen(() => import('./PolyominoTerritory')),
  'treasure-island': screen(() => import('./TreasureIsland')),
  'colour-mancala': screen(() => import('./ColourMancala')),
  'jewel-black-market': screen(() => import('./JewelBlackMarket')),
  'auction-bingo': screen(() => import('./AuctionBingo')),
  'lay-the-grass': screen(() => import('./LayTheGrass')),
  'memory-poker': screen(() => import('./MemoryPoker')),
  'word-block-tower': screen(() => import('./WordBlockTower')),
  'duplicate-photo-buzzer': screen(() => import('./DuplicatePhotoBuzzer')),
  'spinning-puzzle-wheel': screen(() => import('./SpinningPuzzleWheel')),
  'memory-scene-quiz': screen(() => import('./MemorySceneQuiz')),
  'weight-balance-puzzle': screen(() => import('./WeightBalancePuzzle')),
  'hidden-fourth-player': screen(() => import('./HiddenFourthPlayer')),
  'time-auction': screen(() => import('./TimeAuction')),
  'minus-one': screen(() => import('./MinusOne')),
  'metal-cast-puzzle': screen(() => import('./MetalCastPuzzle')),
  'sniper-holdem': screen(() => import('./SniperHoldem')),
  'dice-prediction': screen(() => import('./DicePrediction')),
  'heavy-13': screen(() => import('./Heavy13')),
  'russian-roulette': screen(() => import('./RussianRoulette')),
  'wall-territory': screen(() => import('./WallTerritory')),
  'piggy-bank': screen(() => import('./PiggyBank')),
  'blind-gomoku': screen(() => import('./BlindGomoku')),
  'rising-water-well': screen(() => import('./RisingWaterWell')),
  'unknown-language': screen(() => import('./UnknownLanguage')),
  'piece-puzzle': screen(() => import('./PiecePuzzle')),
  'find-the-differences': screen(() => import('./FindTheDifferences')),
  'secret-code': screen(() => import('./SecretCode')),
  'fence-building': screen(() => import('./FenceBuilding')),
  'symmetry-puzzle': screen(() => import('./SymmetryPuzzle')),
  'big-or-small': screen(() => import('./BigOrSmall')),
  'nine-mens-morris': screen(() => import('./NineMensMorris')),
  'tiger-and-goat': screen(() => import('./TigerAndGoat')),
  'question-and-truth': screen(() => import('./QuestionAndTruth')),
  'card-janggi': screen(() => import('./CardJanggi')),
  'color-link': screen(() => import('./ColorLink')),
  'equation-traffic-light': screen(() => import('./EquationTrafficLight')),
  'flags-around-the-world': screen(() => import('./FlagsAroundTheWorld')),
  gradation: screen(() => import('./Gradation')),
  'hit-stay': screen(() => import('./HitStay')),
  'hidden-word': screen(() => import('./HiddenWord')),
  'point-gomoku': screen(() => import('./PointGomoku')),
  'tower-of-equations': screen(() => import('./TowerOfEquations')),
};
