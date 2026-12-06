<script setup lang="ts">
const breadcrumbsItems = [
  {
    title: "Home",
    disabled: false,
    href: "/",
  },
  {
    title: "App Info",
    disabled: true,
  },
  {
    title: "About",
    disabled: true,
    href: "/about",
  },
];

const items = [
  {
    title: "v0.0.1",
    latest: false,
    subtitle: "The first version of the toolkit.",
    description: [
      "Basic management of War Thunder user skins: install, list and remove them.",
      "Basic application features such as the settings and about pages.",
    ],
  },
  {
    title: "v0.0.2",
    latest: false,
    subtitle: "Mostly user experience improvements and layout changes.",
    description: [
      "Fixed a problem that prevented settings from being saved.",
      "Improved the user skin management page.",
    ],
  },
  {
    title: "v0.0.3",
    latest: false,
    subtitle: "Stronger skin management and a few extra features.",
    description: ["User skin management supports nested folders."],
  },
  {
    title: "v0.0.4",
    latest: false,
    subtitle: "New capabilities and fixes.",
    description: [
      "Added filtering to the user skin management page.",
      "Added user sight management.",
    ],
  },
  {
    title: "v0.0.5",
    latest: true,
    subtitle: "New capabilities and fixes.",
    description: [
      "Refactored the code and sped up extraction of large archives.",
      "Redesigned the home page and added quick links.",
    ],
  },
];
</script>

<template>
  <v-breadcrumbs :items="breadcrumbsItems"></v-breadcrumbs>
  <v-container>
    <v-row>
      <v-col cols="6">
        <v-timeline side="end">
          <v-timeline-item
            v-for="item in items"
            :key="item.title"
            size="small"
            :dot-color="item.latest ? 'success' : 'primary'"
          >
            <v-card
              :color="item.latest ? 'success' : 'primary'"
              :prepend-icon="item.latest ? 'mdi-star-check' : 'mdi-star'"
              variant="outlined"
              width="480"
            >
              <template v-slot:title>
                {{ item.title }} {{ item.latest ? "- latest version" : "" }}
              </template>
              <v-card-subtitle>{{ item.subtitle }}</v-card-subtitle>
              <v-card-text>
                <div v-for="desc in item.description" :key="desc">
                  {{ desc }}
                </div>
              </v-card-text>
            </v-card>
          </v-timeline-item>
        </v-timeline>
      </v-col>
    </v-row>
  </v-container>
</template>

<style scoped></style>
