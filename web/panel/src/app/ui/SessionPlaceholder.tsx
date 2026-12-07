import type { Game } from '@/api';
import { useT } from '@/i18n/texts';
import { isOutdated, type State } from '@/session/state';
import { PlaceholderState } from '@/shared/ui/PlaceholderState';

export type Blocked = 'refused' | 'outdated' | 'offline' | 'connecting' | 'pick';

/** Why no trainer shows, `null` when it can: the open game is listed and the app speaks our protocol. */
export function blocked(state: State, game: Game | null): Blocked | null {
    if (state.refused) return 'refused';
    if (isOutdated(state)) return 'outdated';
    if (!state.hello) return state.link === 'lost' ? 'offline' : 'connecting';
    return game && state.trainer ? null : 'pick';
}

type SessionPlaceholderProps = {
    why: Blocked;
    onOpenLibrary: () => void;
};

export const SessionPlaceholder = ({ why, onOpenLibrary }: SessionPlaceholderProps) => {
    const t = useT();
    switch (why) {
        case 'refused':
            return (
                <PlaceholderState
                    icon="plug"
                    title={t('panel-placeholder-refused')}
                    sub={t('panel-placeholder-refused-body')}
                />
            );
        case 'outdated':
            return (
                <PlaceholderState
                    icon="alert"
                    title={t('panel-placeholder-outdated')}
                    sub={t('panel-placeholder-outdated-body')}
                    action={{ label: t('panel-placeholder-reload'), run: () => location.reload() }}
                />
            );
        case 'offline':
            return (
                <PlaceholderState
                    icon="plug"
                    title={t('panel-placeholder-offline')}
                    sub={t('panel-placeholder-offline-body')}
                />
            );
        case 'connecting':
            return <PlaceholderState icon="loader" title={t('panel-placeholder-connecting')} />;
        case 'pick':
            return (
                <PlaceholderState
                    icon="gamepad-variant-outline"
                    title={t('panel-placeholder-pick')}
                    sub={t('panel-placeholder-pick-body')}
                    action={{ label: t('panel-placeholder-browse'), run: onOpenLibrary }}
                />
            );
    }
};
