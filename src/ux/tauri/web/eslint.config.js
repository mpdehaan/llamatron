// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
// How the page's TypeScript is linted, as clippy lints the Rust (1753 A): ESLint's and typescript-eslint's own rules,
// none written by hand. The limits on a function's depth, parameters, lines and branches stand at the page's worst
// when they were set, and are only ever lowered.
import js from '@eslint/js';
import tseslint from 'typescript-eslint';

/** The page's worst when the limits were set: blocks nested, parameters, lines of one function and its branches. */
const DEEPEST = 4;
const MOST_PARAMETERS = 5;
const MOST_LINES = 94;
const MOST_BRANCHES = 47;

/** The numbers a value may be written as without a name: none, one, and one back. */
const PLAIN_NUMBERS = [0, 1, -1];

/** Files another lane is changing, linted once its batch lands (2307 A). */
const WAITING = [
  'src/apply.tsx',
  'src/icons.tsx',
  'src/input.ts',
  'src/shell/Sidebar.tsx',
  'src/shell/TopBar.tsx',
  'src/widgets/ButtonBar.tsx',
  'src/widgets/GlassTabs.tsx',
];

export default tseslint.config(
  { ignores: ['dist/**', 'node_modules/**', 'src/generated/**', '*.js', '*.mjs', ...WAITING] },
  js.configs.recommended,
  ...tseslint.configs.strictTypeChecked,
  {
    languageOptions: { parserOptions: { projectService: true, tsconfigRootDir: import.meta.dirname } },
    rules: {
      '@typescript-eslint/restrict-template-expressions': ['error', { allowNumber: true }],
      '@typescript-eslint/switch-exhaustiveness-check': 'error',
      '@typescript-eslint/naming-convention': [
        'error',
        { selector: ['variable', 'parameter'], types: ['boolean'], format: null, prefix: ['is', 'has', 'can'] },
      ],
      '@typescript-eslint/no-magic-numbers': [
        'error',
        { ignore: PLAIN_NUMBERS, ignoreEnums: true, ignoreReadonlyClassProperties: true, ignoreTypeIndexes: true },
      ],
      eqeqeq: 'error',
      'prefer-const': 'error',
      'no-var': 'error',
      curly: 'error',
      'prefer-template': 'error',
      'prefer-spread': 'error',
      'prefer-object-spread': 'error',
      'no-new-wrappers': 'error',
      'no-new-func': 'error',
      'no-eval': 'error',
      'no-with': 'error',
      'no-extend-native': 'error',
      'no-void': ['error', { allowAsStatement: true }],
      'default-case-last': 'error',
      'max-depth': ['error', DEEPEST],
      'max-params': ['error', MOST_PARAMETERS],
      'max-lines-per-function': ['error', MOST_LINES],
      complexity: ['error', MOST_BRANCHES],
      'no-restricted-syntax': [
        'error',
        {
          selector: 'SwitchCase > Literal.test[value=/./]',
          message: 'a case label is a named constant, from the generated types where it names a Rust case',
        },
      ],
    },
  },
);
