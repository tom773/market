<script lang="ts">
    import { market } from '$lib/market.svelte';

    let side = $state<'Buy' | 'Sell'>('Buy');
    let type = $state<'Limit' | 'Market'>('Limit');
    let selectedSymbol = $state<string>('');
    let price = $state<number>(0);
    let quantity = $state<number>(0);
    let isSubmitting = $state(false);

    let availableSymbols = $derived(Object.keys(market.books).sort());

    $effect(() => {
        if (!selectedSymbol && availableSymbols.length > 0) {
            selectedSymbol = availableSymbols[0];
        }
    });

    let total = $derived(price * quantity);
    let isValid = $derived(quantity > 0 && selectedSymbol != '' && (type == 'Market' || price > 0));

    function handleSubmit() {
        if (!isValid || isSubmitting) return;

        isSubmitting = true;

        const payload = {
            symbol: selectedSymbol,
            side: side,
            order_type: type,
            price: Math.floor(price * 100),
            quantity: quantity,
        };

        market.placeOrder(payload);

        setTimeout(() => {
            isSubmitting = false;
            quantity = 0;
        }, 500);
    }
</script>

<div class="card bg-base-200 shadow-lg border border-base-300 w-full">
    <div class="p-3 flex flex-col xl:flex-row gap-4 items-end xl:items-center justify-between">
        <div class="flex gap-3 w-full xl:w-auto">
            <div class="form-control w-32 shrink-0">
                <label class="label pt-0 pb-1" for="symbol-select">
                    <span class="label-text text-[10px] uppercase font-bold text-base-content/50">Asset</span>
                </label>
                <select id="symbol-select" class="select select-bordered select-sm w-full font-mono" bind:value={selectedSymbol}>
                    {#each availableSymbols as sym}
                        <option value={sym}>{sym}</option>
                    {/each}
                </select>
            </div>

            <div class="form-control">
                <label class="label pt-0 pb-1" for="side-toggle">
                    <span class="label-text text-[10px] uppercase font-bold text-base-content/50">Side</span>
                </label>
                <div class="join" id="side-toggle">
                    <button class="join-item btn btn-sm border-0 w-16 transition-colors {side === 'Buy' ? 'bg-success/60 text-white hover:bg-success/70' : 'bg-base-100 text-base-content/50 hover:bg-base-300'}" onclick={() => (side = 'Buy')}> BUY </button>
                    <button class="join-item btn btn-sm border-0 w-16 transition-colors {side === 'Sell' ? 'bg-error/60 text-white hover:bg-error/70' : 'bg-base-100 text-base-content/50 hover:bg-base-300'}" onclick={() => (side = 'Sell')}> SELL </button>
                </div>
            </div>

            <div class="form-control">
                <label class="label pt-0 pb-1" for="type-toggle">
                    <span class="label-text text-[10px] uppercase font-bold text-base-content/50">Type</span>
                </label>
                <div class="join" id="type-toggle">
                    <button class="join-item btn btn-sm w-16 {type === 'Limit' ? 'btn-neutral' : 'btn-ghost bg-base-100 text-base-content/50'}" onclick={() => (type = 'Limit')}>Limit</button>
                    <button class="join-item btn btn-sm w-16 {type === 'Market' ? 'btn-neutral' : 'btn-ghost bg-base-100 text-base-content/50'}" onclick={() => (type = 'Market')}>MKT</button>
                </div>
            </div>
        </div>

        <div class="flex gap-3 w-full grow">
            <div class="form-control grow relative">
                <label class="label pt-0 pb-1" for="price-input">
                    <span class="label-text text-[10px] uppercase font-bold text-base-content/50">Price</span>
                </label>
                <div class="flex flex-row items-center">
                    <span class="absolute left-3 text-xs text-base-content/30 z-10">$</span>
                    <input id="price-input" type="number" step="0.01" disabled={type === 'Market'} class="input input-bordered input-sm font-mono text-right pl-6 w-full {type === 'Market' ? 'input-disabled bg-base-100/30 text-transparent placeholder-transparent' : ''}" bind:value={price} placeholder="0.00" />
                    {#if type === 'Market'}
                        <div class="absolute right-3 text-xs font-bold text-base-content/30 pointer-events-none">MARKET</div>
                    {/if}
                </div>
            </div>

            <div class="form-control grow">
                <label class="label pt-0 pb-1" for="qty-input">
                    <span class="label-text text-[10px] uppercase font-bold text-base-content/50">Qty</span>
                </label>
                <input id="qty-input" type="number" min="1" step="1" class="input input-bordered input-sm font-mono text-right w-full" bind:value={quantity} />
            </div>
        </div>

        <div class="flex gap-4 items-end w-full xl:w-auto">
            <div class="flex flex-col items-end justify-center h-8 mb-1 min-w-20">
                <span class="text-[10px] font-bold text-base-content/40 uppercase">Est. Total</span>
                <span class="font-mono text-sm font-bold opacity-80">
                    {type === 'Market' ? '---' : `$${total.toFixed(2)}`}
                </span>
            </div>

            <button class="btn w-32 shadow-lg border-0 text-white font-bold tracking-widest" class:cursor-not-allowed={!isValid} class:bg-success={side === 'Buy' && isValid} class:bg-error={side === 'Sell' && isValid} onclick={handleSubmit}>
                {#if isSubmitting}
                    <span class="loading loading-spinner loading-xs"></span>
                {:else}
                    {side.toUpperCase()}
                {/if}
            </button>
        </div>
    </div>
</div>
