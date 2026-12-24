// Panneau Studio de la génération 3D.
//
// Le moteur n'est pas encore là : l'outil du morph répond toujours par un refus.
// Le panneau le dit d'emblée, plutôt que de proposer un formulaire qui ne peut
// rien produire.
(function () {
  "use strict";

  // ── Le gabarit du panneau ─────────────────────────────────────────────────
  // Rendu dans le document, avec les seules classes de l'application : le
  // thème clair ou sombre s'applique sans rien recopier. Le texte passe par
  // `textContent`, jamais par du HTML assemblé.

  /** Les propriétés de style se posent une à une, jamais par l'attribut
   *  `style` : la politique de sécurité de l'application peut le bloquer. */
  function poser(noeud, styles) {
    for (const [cle, valeur] of Object.entries(styles || {})) noeud.style[cle] = valeur;
    return noeud;
  }

  function el(balise, attributs, enfants, styles) {
    const noeud = document.createElement(balise);
    for (const [cle, valeur] of Object.entries(attributs || {})) {
      if (valeur === false || valeur == null) continue;
      noeud.setAttribute(cle, valeur === true ? "" : String(valeur));
    }
    noeud.append(...(enfants || []));
    return poser(noeud, styles);
  }

  function pont() {
    return window.locaryn || window.LocarynPluginAPI || null;
  }

  function bloc(titre, enfants) {
    const tete = titre ? [el("h3", { class: "locaryn-gen-label" }, [titre], { margin: "0" })] : [];
    return el("section", { class: "locaryn-gen-block" }, [...tete, ...enfants]);
  }

  function indication(texte) {
    return el("p", { class: "locaryn-field-hint" }, texte ? [texte] : []);
  }

  function bouton(texte, genre, action) {
    const b = el("button", { type: "button", class: genre === "principal" ? "locaryn-btn-primary" : "locaryn-btn-ghost" }, [texte], {
      minHeight: "40px",
    });
    b.addEventListener("click", action);
    return b;
  }

  class Locaryn3DGenPanel extends HTMLElement {
    connectedCallback() {
      if (this.firstChild) return;
      this.style.display = "block";
      const ouvrir = (vue) => () => pont().ui.dispatchAction("navigate", { view: vue });
      this.append(
        poser(
          bloc("Génération 3D", [
            el("p", {}, ["Ce morph ne crée pas encore d'objet 3D : il ne contient aucun moteur de maillage."], { margin: "0", lineHeight: "1.55" }),
            indication("Il ajoute des modèles 3D au catalogue. Ils peuvent être téléchargés, mais rien ne les utilise pour l'instant."),
            el("div", { class: "locaryn-field-actions" }, [
              bouton("Voir les modèles", "discret", ouvrir("models")),
              bouton("Gérer les morphs", "discret", ouvrir("extensions")),
            ]),
          ]),
          { maxWidth: "720px" },
        ),
      );
    }
  }

  if (!customElements.get("locaryn-3d-gen-panel")) {
    customElements.define("locaryn-3d-gen-panel", Locaryn3DGenPanel);
  }
})();
