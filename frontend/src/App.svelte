<script lang="ts">
import PublicPanel from "./lib/PublicPanel.svelte";
let activeTab = $state<"public" | "voter" | "admin">('public'); 


</script>
<nav>
<button onclick={() => (activeTab = 'voter')}>Voter</button>
<button onclick={() => (activeTab = 'public')}>Public</button>
<button onclick={() => (activeTab = 'admin')}>Admin</button>
</nav>


{#if activeTab == "public"}
<PublicPanel />
{/if}