import { describe, expect, it } from 'vitest';

import { texts } from './texts';

describe('texts', () => {
    it('answers from the override, then the shipped file, then English', () => {
        const { t } = texts('fr', ['panel-placeholder-pick = Choisir\n']);
        expect(t('panel-placeholder-pick')).toBe('Choisir');
        expect(t('panel-placeholder-browse')).toBe('Ouvrir la bibliothèque');
        expect(texts('xx').t('panel-placeholder-browse')).toBe('Open the library');
    });

    it('falls past a layer that cannot format its message', () => {
        const { t } = texts('fr', ['panel-library-no-match = Rien { $other }\n']);
        expect(t('panel-library-no-match', { query: 'x' })).toMatch(/^Aucun jeu ne correspond.*x/);
    });

    it('shows the id of a message nothing has', () => {
        expect(texts('en').t('panel-nothing')).toBe('panel-nothing');
    });
});
