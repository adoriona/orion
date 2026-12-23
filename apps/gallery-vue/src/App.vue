<script setup lang="ts">
import { computed, ref } from "vue";
import icons from "../../gallery/src/art/icons.png";
import { cellBox, MATERIALS, SUPPLIES } from "../../gallery/src/supplies";
import "../../gallery/src/style.css";

const turn = ref(0);
const selected = ref(SUPPLIES[0]);
const material = computed(() => MATERIALS[turn.value % MATERIALS.length]);
</script>

<template>
  <div :class="`screen ${material.toLowerCase()}`">
    <div class="supplies">
      <button
        v-for="supply in SUPPLIES"
        :key="supply.name"
        :class="supply.name === selected.name ? 'slot selected' : 'slot'"
        @click="selected = supply"
      >
        <img class="icon" :src="icons" :style="{ objectViewBox: cellBox(supply.cell) }" />
      </button>
    </div>
    <div class="details">
      <img class="portrait" :src="icons" :style="{ objectViewBox: cellBox(selected.cell) }" />
      <span class="name">{{ selected.name }}</span>
      <span class="material">{{ material }}</span>
      <button class="primary" @click="turn++">Change material</button>
    </div>
  </div>
</template>
