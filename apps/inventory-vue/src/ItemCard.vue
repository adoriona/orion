<script setup lang="ts">
import type { PropType } from "vue";
import { ICONS } from "./icons";
import type { Item } from "./item";

defineProps({
  item: { type: Object as PropType<Item>, required: true },
  selected: Boolean,
});
defineEmits<{ select: [] }>();
</script>

<template>
  <div :class="selected ? 'item selected' : 'item'" tabindex="0" @click="$emit('select')">
    <img class="icon" :src="ICONS[item.kind]" />
    <span :class="`kind ${item.kind}`">{{ item.kind }}</span>
    <span class="item-name">{{ item.name }}</span>
    <span class="count">x{{ item.count }}</span>
  </div>
</template>
