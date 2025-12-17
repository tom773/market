<script lang="ts">
    import './layout.css';
    import favicon from '$lib/assets/favicon.svg';
    import { market } from '$lib/market.svelte';
    import { onMount } from 'svelte';

    let { children } = $props();

    onMount(() => {
        market.connect(); // Uncomment when Rust backend is ready
    });
</script>

<svelte:head>
    <link rel="icon" href={favicon} />
</svelte:head>

<main class="min-h-screen mx-auto w-7xl p-6 flex flex-col items-center justify-center">
    <nav class="flex w-full justify-between items-center border-b border-base-300">
        <div>
            <h1 class="text-3xl font-bold tracking-tight text-primary">
                MARKET<span class="text-base-content">SIM</span>
            </h1>
            <p class="text-sm text-base-content/60">Real-time Order Matching Engine</p>
        </div>

        <div class="flex gap-4 items-center">
            <div class="stats shadow h-16">
                <div class="stat px-4 py-1">
                    <div class="stat-value text-sm flex items-center gap-2">
                        {#if market.connected}
                            <span class="badge badge-success badge-xs"></span> LIVE
                        {:else}
                            <span class="badge badge-error badge-xs"></span> OFFLINE
                        {/if}
                    </div>
                </div>
            </div>
            <button class="btn btn-outline btn-secondary btn-sm">Reset Sim</button>
        </div>
    </nav>
    {@render children()}
</main>
