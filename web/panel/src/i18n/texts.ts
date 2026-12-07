import projected from 'virtual:panel-locales';
import { FluentBundle, FluentResource, type FluentVariable } from '@fluent/bundle';
import { createContext, useContext } from 'react';

/** The panel's messages of `locales/<tag>.ftl`, by tag. */
const SOURCES = new Map(Object.entries(projected));

function bundle(tag: string, source = SOURCES.get(tag) ?? ''): FluentBundle {
    const made = new FluentBundle(tag, { useIsolating: false });
    made.addResource(new FluentResource(source));
    return made;
}

const ENGLISH = bundle('en');

export type T = (id: string, args?: Record<string, FluentVariable>) => string;

/** The app's language: its tag, for numbers, and its captions. */
export type Words = { tag: string; t: T };

/**
 * Captions in `tag`: the user's override `layers` the app sent, then the shipped file, then English. A layer
 * that lacks a message or cannot format it falls to the next; English answers whatever it can.
 */
export function texts(tag: string, layers: readonly string[] = []): Words {
    const shipped = SOURCES.has(tag) && tag !== 'en' ? [bundle(tag)] : [];
    const stack = [...layers.map((source) => bundle(tag, source)), ...shipped];
    const t: T = (id, args) => {
        for (const source of stack) {
            const message = source.getMessage(id);
            if (!message?.value) continue;
            const errors: Error[] = [];
            const text = source.formatPattern(message.value, args, errors);
            if (errors.length === 0) return text;
        }
        const message = ENGLISH.getMessage(id);
        return message?.value ? ENGLISH.formatPattern(message.value, args) : id;
    };
    return { tag, t };
}

export const Texts = createContext<Words>(texts('en'));

export const useT = (): T => useContext(Texts).t;

export const useLanguage = (): string => useContext(Texts).tag;
