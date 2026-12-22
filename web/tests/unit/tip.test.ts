// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest';
import { showTip, tip } from '../../src/lib/tip';

describe('tip', () => {
  it('leaves an open tooltip alone for an update with the same text', () => {
    const n = document.createElement('span');
    document.body.append(n);
    // An attachment from an action updates on any dependency, not only on new text.
    const action = tip(n, 'a') as { update(next: string): void; destroy(): void };
    showTip(n);
    const measure = vi.spyOn(n, 'getBoundingClientRect');
    action.update('a');
    expect(measure).not.toHaveBeenCalled();
    action.update('b');
    expect(measure).toHaveBeenCalled();
    action.destroy();
    n.remove();
  });
});
