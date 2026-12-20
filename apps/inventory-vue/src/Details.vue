<script setup lang="ts">
import { useHostCommand } from "@adoriona/orion-vue";
import type { PropType } from "vue";
import type { Item } from "./item";

defineProps({ item: { type: Object as PropType<Item>, default: undefined } });
const emit = defineEmits<{ result: [text: string] }>();
const consume = useHostCommand("inventory.use");
const drop = useHostCommand("inventory.drop");
const report = (text: string) => emit("result", text);
const fail = (error: Error) => report(error.message);

function onUse(item: Item) {
  consume({ slot: item.slot }).then(report, fail);
}

function onDrop(item: Item) {
  drop({ slot: item.slot }).then(() => report(`Dropped one ${item.name}`), fail);
}
</script>

<template>
  <div v-if="!item" class="details empty">Select an item</div>
  <div v-else class="details">
    <span class="details-name">{{ item.name }}</span>
    <span class="details-kind">{{ item.kind }} · {{ item.count }} left</span>
    <div class="actions">
      <button class="button primary" @click="onUse(item)">Use</button>
      <button class="button" @click="onDrop(item)">Drop</button>
    </div>
  </div>
</template>
