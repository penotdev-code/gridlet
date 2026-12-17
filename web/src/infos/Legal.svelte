<script>
  // Legal pages of the shop: mentions légales, CGV, confidentialité.
  // One page with three sections, reached by #mentions, #cgv, #confidentialite.
  import { SELLER, HOST, MEDIATOR, DELAYS, LAST_UPDATE, LEGAL_INCOMPLETE } from '../lib/legal.js'

  const home = import.meta.env.BASE_URL
</script>

<div class="page">
  <header>
    <a class="back" href={home}>← Retour à Gridlet</a>
    <nav aria-label="Informations légales">
      <a href="#mentions">Mentions légales</a>
      <a href="#cgv">Conditions générales de vente</a>
      <a href="#confidentialite">Confidentialité</a>
    </nav>
  </header>

  {#if LEGAL_INCOMPLETE}
    <p class="warn">Brouillon : certaines informations du vendeur restent à compléter.</p>
  {/if}

  <article id="mentions">
    <h1>Mentions légales</h1>
    <h2>Éditeur du site et vendeur</h2>
    <p>
      {SELLER.name}, entrepreneur individuel, exerçant sous le nom commercial {SELLER.brand}.<br />
      Adresse : {SELLER.address}<br />
      SIREN : {SELLER.siren}, immatriculé au {SELLER.register}.<br />
      {SELLER.vat}.<br />
      Contact : {SELLER.email} · {SELLER.phone}<br />
      Directeur de la publication : {SELLER.name}.
    </p>
    <h2>Hébergeur</h2>
    <p>{HOST.name}, {HOST.address}, téléphone {HOST.phone}, <a href={HOST.site}>{HOST.site}</a>.</p>
    <h2>Propriété intellectuelle</h2>
    <p>
      Les textes, visuels et le logiciel de ce site appartiennent à {SELLER.name}. Les polices
      utilisées pour la gravure sont publiées sous licence SIL Open Font License.
    </p>
  </article>

  <article id="cgv">
    <h1>Conditions générales de vente</h1>
    <p class="muted">En vigueur au {LAST_UPDATE}.</p>

    <h2>1. Objet</h2>
    <p>
      Les présentes conditions régissent les ventes conclues sur ce site entre {SELLER.name}
      (« le vendeur ») et toute personne qui y passe commande (« le client »). Le site propose
      des lettres en bois (MDF 3 mm) découpées et gravées au laser selon les mots choisis par le
      client, vendues seules ou collées dans un cadre. Passer commande vaut acceptation des
      présentes conditions.
    </p>

    <h2>2. Produits personnalisés</h2>
    <p>
      Chaque commande est fabriquée à la demande, d'après les mots, la police, la taille, le
      mode et le cadre choisis par le client. Le client vérifie l'orthographe et l'aperçu avant de
      payer : la commande est fabriquée telle qu'elle a été validée. Le bois étant une matière
      naturelle, la teinte et les traces de gravure peuvent varier légèrement d'une pièce à
      l'autre. Les lettres sont de petites pièces : elles ne sont pas un jouet et doivent être
      tenues hors de portée des enfants de moins de 3 ans.
    </p>

    <h2>3. Prix</h2>
    <p>
      Les prix sont indiqués en euros, toutes taxes comprises ({SELLER.vat}). Le total affiché
      avant le paiement comprend les frais de livraison. Le prix applicable est celui affiché au
      moment de la validation de la commande.
    </p>

    <h2>4. Commande et paiement</h2>
    <p>
      Le client compose sa grille, choisit son mode de livraison, vérifie le récapitulatif, accepte
      les présentes conditions puis valide la commande avec obligation de paiement. Le paiement se
      fait par carte bancaire sur la page sécurisée de notre prestataire de paiement ; le vendeur
      n'a jamais accès aux numéros de carte. La commande est ferme dès la confirmation du
      paiement. Un e-mail de confirmation récapitulant la commande est alors envoyé au client ;
      une facture est disponible sur simple demande.
    </p>

    <h2>5. Fabrication et livraison</h2>
    <p>
      La commande est fabriquée sous {DELAYS.making} à compter du paiement, puis expédiée en France
      métropolitaine par le mode choisi (point relais ou domicile). Délai d'acheminement indicatif :
      {DELAYS.delivery}. Sans livraison dans un délai de 30 jours après la commande, le client peut
      résoudre la vente dans les conditions des articles L. 216-6 et suivants du Code de la
      consommation. Les risques de perte ou d'endommagement passent au client à la remise du colis.
      En cas de colis abîmé, le client est invité à émettre des réserves auprès du transporteur et à
      nous envoyer des photos à {SELLER.email}.
    </p>

    <h2>6. Absence de droit de rétractation</h2>
    <p>
      Les produits étant confectionnés selon les spécifications du client et nettement
      personnalisés, le droit de rétractation ne s'applique pas, conformément à l'article
      L. 221-28, 3° du Code de la consommation. Cela n'affecte pas les garanties légales
      ci-dessous : une pièce défectueuse, cassée ou non conforme à la commande est refaite ou
      remboursée.
    </p>

    <h2>7. Garanties légales</h2>
    <div class="box">
      <p>
        Le consommateur dispose d'un délai de deux ans à compter de la délivrance du bien pour
        obtenir la mise en œuvre de la garantie légale de conformité en cas d'apparition d'un défaut
        de conformité. Durant ce délai, le consommateur n'est tenu d'établir que l'existence du
        défaut de conformité et non la date d'apparition de celui-ci.
      </p>
      <p>
        La garantie légale de conformité emporte obligation pour le professionnel, le cas échéant,
        de fournir toutes les mises à jour nécessaires au maintien de la conformité du bien.
      </p>
      <p>
        La garantie légale de conformité donne au consommateur droit à la réparation ou au
        remplacement du bien dans un délai de trente jours suivant sa demande, sans frais et sans
        inconvénient majeur pour lui.
      </p>
      <p>
        Le consommateur peut obtenir une réduction du prix d'achat en conservant le bien ou mettre
        fin au contrat en se faisant rembourser intégralement contre restitution du bien, si : 1° le
        professionnel refuse de réparer ou de remplacer le bien ; 2° la réparation ou le
        remplacement du bien intervient après un délai de trente jours ; 3° la réparation ou le
        remplacement du bien occasionne un inconvénient majeur pour le consommateur, notamment
        lorsque le consommateur supporte définitivement les frais de reprise ou d'enlèvement du bien
        non conforme, ou s'il supporte les frais d'installation du bien réparé ou de remplacement ;
        4° la non-conformité du bien persiste en dépit de la tentative de mise en conformité du
        vendeur restée infructueuse.
      </p>
      <p>
        Le consommateur a également droit à une réduction du prix du bien ou à la résolution du
        contrat lorsque le défaut de conformité est si grave qu'il justifie que la réduction du prix
        ou la résolution du contrat soit immédiate. Le consommateur n'est alors pas tenu de demander
        la réparation ou le remplacement du bien au préalable.
      </p>
      <p>
        Le consommateur n'a pas droit à la résolution de la vente si le défaut de conformité est
        mineur.
      </p>
      <p>
        Toute période d'immobilisation du bien en vue de sa réparation ou de son remplacement
        suspend la garantie qui restait à courir jusqu'à la délivrance du bien remis en état.
      </p>
      <p>
        Les droits mentionnés ci-dessus résultent de l'application des articles L. 217-1 à L. 217-32
        du code de la consommation.
      </p>
      <p>
        Le vendeur qui fait obstacle de mauvaise foi à la mise en œuvre de la garantie légale de
        conformité encourt une amende civile d'un montant maximal de 300 000 euros, qui peut être
        porté jusqu'à 10 % du chiffre d'affaires moyen annuel (article L. 241-5 du code de la
        consommation).
      </p>
      <p>
        Le consommateur bénéficie également de la garantie légale des vices cachés en application
        des articles 1641 à 1649 du code civil, pendant une durée de deux ans à compter de la
        découverte du défaut. Cette garantie donne droit à une réduction de prix si le bien est
        conservé ou à un remboursement intégral contre restitution du bien.
      </p>
    </div>
    <p>Pour toute demande : {SELLER.email}, en joignant le numéro de commande et des photos.</p>

    <h2>8. Réclamations et médiation</h2>
    <p>
      Toute réclamation peut être adressée à {SELLER.email}. En cas de litige non résolu, le client
      peut recourir gratuitement au médiateur de la consommation dont relève le vendeur :
      {MEDIATOR.name}, {MEDIATOR.address}, {MEDIATOR.site}. Le client doit d'abord avoir tenté de
      résoudre le litige par écrit directement avec le vendeur.
    </p>

    <h2>9. Emballages</h2>
    <p>Identifiant unique REP emballages ménagers : {SELLER.idu}.</p>

    <h2>10. Droit applicable</h2>
    <p>
      Les présentes conditions sont soumises au droit français. Le client consommateur conserve la
      protection des dispositions impératives de la loi de son pays de résidence.
    </p>
  </article>

  <article id="confidentialite">
    <h1>Politique de confidentialité</h1>
    <p class="muted">En vigueur au {LAST_UPDATE}.</p>
    <h2>Responsable du traitement</h2>
    <p>{SELLER.name}, {SELLER.address}, {SELLER.email}.</p>

    <h2>Données collectées et pourquoi</h2>
    <ul>
      <li>
        <strong>Configuration de la grille</strong> (mots, options) : calculée dans votre navigateur ;
        elle n'est envoyée que si vous commandez.
      </li>
      <li>
        <strong>Commande</strong> : nom, e-mail, téléphone, adresse de livraison ou point relais,
        contenu et montant de la commande. Finalité : fabriquer, expédier et suivre votre commande,
        vous contacter à son sujet. Base légale : exécution du contrat.
      </li>
      <li>
        <strong>Comptabilité</strong> : pièces de vente conservées 10 ans. Base légale : obligation
        légale (Code de commerce).
      </li>
      <li>
        <strong>Paiement</strong> : traité par notre prestataire de paiement (Stripe), qui peut
        utiliser des traceurs nécessaires à la sécurité et à la lutte contre la fraude. Nous ne
        recevons jamais vos numéros de carte.
      </li>
    </ul>
    <p>
      Aucune donnée n'est vendue ni utilisée pour de la publicité. Le site n'utilise aucun cookie de
      mesure d'audience ni de publicité ; les polices sont hébergées sur nos serveurs.
    </p>

    <h2>Destinataires</h2>
    <p>
      Uniquement les prestataires nécessaires : hébergement du site ({HOST.name}, France), base de
      données (Supabase, serveurs dans l'Union européenne, région Paris), paiement (Stripe), et le
      transporteur choisi pour la livraison, qui reçoit vos nom, adresse et coordonnées de contact.
    </p>

    <h2>Durée de conservation</h2>
    <p>
      Les données de commande sont conservées 3 ans après la livraison pour le suivi client et les
      garanties, puis supprimées, sauf les pièces comptables conservées 10 ans.
    </p>

    <h2>Vos droits</h2>
    <p>
      Vous pouvez demander l'accès, la rectification, l'effacement ou la portabilité de vos données,
      et vous opposer à un traitement ou en demander la limitation, en écrivant à {SELLER.email}.
      Vous pouvez aussi introduire une réclamation auprès de la CNIL (<a href="https://www.cnil.fr"
        >www.cnil.fr</a
      >).
    </p>
  </article>
</div>

<style>
  .page {
    max-width: 760px;
    margin: 0 auto;
    padding: 24px 24px 64px;
    line-height: 1.6;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 12px 24px;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 24px;
  }
  nav {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
  }
  a {
    color: #1f5e4b;
  }
  article {
    padding-top: 24px;
    margin-top: 24px;
    border-top: 1px solid #e5ded2;
  }
  h1 {
    font-size: 1.6rem;
    margin: 0 0 8px;
  }
  h2 {
    font-size: 1.05rem;
    margin: 24px 0 6px;
  }
  .muted {
    color: #6b6358;
  }
  .box {
    border: 1px solid #c9a06a;
    border-radius: 12px;
    padding: 4px 16px;
    font-size: 0.92rem;
  }
  .warn {
    background: #fff3d6;
    border-radius: 10px;
    padding: 10px 14px;
  }
</style>
