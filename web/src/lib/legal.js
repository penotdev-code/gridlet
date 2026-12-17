// Seller identity shown in the legal pages (mentions légales, CGV,
// confidentialité). Fill every « À COMPLÉTER » before opening sales:
// the site warns in the console while one remains.

export const SELLER = {
  // Nom et prénom, suivis de « EI » (obligatoire pour un entrepreneur individuel).
  name: 'À COMPLÉTER (Prénom Nom EI)',
  brand: 'Gridlet',
  // Adresse de l'entreprise (une adresse de domiciliation est possible).
  address: 'À COMPLÉTER',
  siren: 'À COMPLÉTER',
  // Mention RNE : « Immatriculée au Registre national des entreprises ».
  register: 'Registre national des entreprises (RNE)',
  email: 'À COMPLÉTER',
  phone: 'À COMPLÉTER',
  // Franchise en base de TVA (micro-entreprise sous le seuil).
  vat: 'TVA non applicable, article 293 B du CGI',
  // Identifiant unique REP emballages (Citeo ou Léko), à afficher dans les CGV.
  idu: 'À COMPLÉTER',
}

export const HOST = {
  name: 'OVH SAS',
  address: '2 rue Kellermann, 59100 Roubaix, France',
  phone: '1007',
  site: 'https://www.ovhcloud.com',
}

// Médiateur de la consommation auquel le vendeur a adhéré (obligatoire).
export const MEDIATOR = {
  name: 'À COMPLÉTER',
  address: 'À COMPLÉTER',
  site: 'À COMPLÉTER',
}

// Délais annoncés au client.
export const DELAYS = {
  making: '5 jours ouvrés',
  delivery: '2 à 5 jours ouvrés après expédition',
}

export const LAST_UPDATE = '17 décembre 2026'

const missing = JSON.stringify({ SELLER, MEDIATOR }).includes('À COMPLÉTER')
if (missing) console.warn('Gridlet : informations légales à compléter dans web/src/lib/legal.js')
export const LEGAL_INCOMPLETE = missing
