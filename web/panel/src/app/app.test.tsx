import { act, cleanup, render, screen } from '@testing-library/preact';
import { afterEach, expect, it } from 'vitest';

import { VERSION } from '@/api';
import { opened, receive } from '@/session/store';

import { App } from './app';

afterEach(async () => {
    await act(cleanup);
    document.documentElement.lang = 'en';
    delete document.documentElement.dataset.script;
    document.documentElement.style.removeProperty('--deck-accent');
});

it('uses Japanese captions, language and script after the desktop sends ja', () => {
    render(<App />);
    act(() => {
        opened();
        receive({ type: 'hello', version: VERSION, accent: '#b4f000' });
        receive({ type: 'locale', tag: 'ja', layers: [], script: 'ja' });
    });

    expect(document.documentElement.lang).toBe('ja');
    expect(document.documentElement.dataset.script).toBe('ja');
    expect(screen.getByText('ゲームを選択')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'ライブラリを開く' })).toBeTruthy();
});

it('shows the override layer over the shipped caption', () => {
    render(<App />);
    act(() => {
        opened();
        receive({ type: 'hello', version: VERSION, accent: '#b4f000' });
        receive({
            type: 'locale',
            tag: 'ja',
            layers: ['panel-placeholder-pick = 選んでください\n'],
            script: 'ja',
        });
    });

    expect(screen.getByText('選んでください')).toBeTruthy();
    expect(screen.getByRole('button', { name: 'ライブラリを開く' })).toBeTruthy();
});

it('uses Traditional Chinese captions and its font script after the desktop sends zh-TW', () => {
    render(<App />);
    act(() => {
        opened();
        receive({ type: 'hello', version: VERSION, accent: '#b4f000' });
        receive({ type: 'locale', tag: 'zh-TW', layers: [], script: 'cjk_tc' });
    });

    expect(document.documentElement.lang).toBe('zh-TW');
    expect(document.documentElement.dataset.script).toBe('cjk_tc');
    expect(screen.getByText('選擇遊戲')).toBeTruthy();
    expect(screen.getByRole('button', { name: '開啟收藏庫' })).toBeTruthy();
});
