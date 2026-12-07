/** Each `locales/<tag>.ftl` by tag, its `panel-*` messages only (`locales.ts`). */
declare module 'virtual:panel-locales' {
    const sources: Record<string, string>;
    export default sources;
}
