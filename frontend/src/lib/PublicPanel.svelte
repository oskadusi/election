<script lang="ts">
import { onMount } from "svelte";
import { getSettings,  getHealth, getCandidates, getResults} from "./api";
import type { ElectionSettings, Candidate, ResultResponse } from "./types";

let loading = $state(true);

let settings = $state<ElectionSettings | null >(null);
let candidates = $state<Candidate[]>([]);
let results = $state<ResultResponse | null >(null);

let error = $state<string | null>(null);

async function LoadData() {
    loading = true;
    error = null;
    try {
        settings = await getSettings();
        candidates = await getCandidates();
        results = settings.publish_results ? await getResults() : null;
    } catch (e) {
        error = e instanceof Error ? e.message : "Gagal memuat";
    } finally {
        loading = false;
    }
}

onMount(LoadData);



</script>

{#if loading}
    <p>Loading...</p>
{:else if error}
<p class="error">{error}</p>
{:else}
    
    {#each candidates as candidate (candidate.id)}
        <div>
            <h1>{candidate.number}</h1>
            <p>{candidate.leader}</p> 
            <p>{candidate.co_leader}</p>
            <p>{candidate.tagline}</p>
            <p>{candidate.vision}</p>
            <p>{candidate.mission}</p>

        </div>
    {/each}
{/if}
