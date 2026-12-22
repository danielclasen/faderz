<script lang="ts">
  import { fromAction } from 'svelte/attachments';
  import { hold } from '../../src/lib/hold';

  let on = $state(false);
  export function flip() {
    on = true;
  }
</script>

<button class={['chip', { on }]} {@attach fromAction(hold, () => ({ ms: 500, fire: () => {} }))}>key</button>
