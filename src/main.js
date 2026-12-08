const { invoke } = window.__TAURI__.core;

let currentLang = "ru";

const i18n = {
  ru: {
    newGoalTitle: "Новая цель",
    addBtn: "Добавить цель",
    calcTitle: "Прогноз срока и курс ЦБ",
    calcBtn: "Рассчитать срок",
    depositBtn: "Пополнить",
    parseUrlBtn: "По ссылке",
    deleteBtn: "Удалить",
    completed: "Выполнено",
    emptyGoals: "Пока нет целей. Добавьте первую цель выше!",
    urlPlaceholder: "Ссылка на товар (обновить цену)",
    amountPlaceholder: "Сумма",
  },
  en: {
    newGoalTitle: "New Goal",
    addBtn: "Add Goal",
    calcTitle: "Timeline & CBR Rates",
    calcBtn: "Calculate",
    depositBtn: "Deposit",
    parseUrlBtn: "From URL",
    deleteBtn: "Delete",
    completed: "Completed",
    emptyGoals: "No goals yet. Add your first goal above!",
    urlPlaceholder: "Product URL (refresh price)",
    amountPlaceholder: "Amount",
  },
};

function showToast(msg, isError = false) {
  const el = document.getElementById("toast");
  el.textContent = msg;
  el.style.borderLeftColor = isError ? "#da3633" : "#4f8cff";
  el.classList.remove("hidden");
  setTimeout(() => el.classList.add("hidden"), 4000);
}

function applyLanguage() {
  const dict = i18n[currentLang];
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.getAttribute("data-i18n");
    if (dict[key]) el.textContent = dict[key];
  });
  document.getElementById("lang-toggle").textContent = currentLang === "ru" ? "EN" : "RU";
}

async function refreshUI() {
  try {
    const [goals, summary] = await Promise.all([
      invoke("get_goals"),
      invoke("get_status_summary"),
    ]);

    // Обновляем статус-бар внизу окна
    document.getElementById("status-left").textContent =
      currentLang === "ru"
        ? `Целей: ${summary.total_goals} (активных: ${summary.active_goals})`
        : `Goals: ${summary.total_goals} (active: ${summary.active_goals})`;

    document.getElementById("status-center").textContent =
      currentLang === "ru"
        ? `Накоплено: ${summary.total_saved_rub.toFixed(0)} / ${summary.total_target_rub.toFixed(0)} ₽ (${summary.overall_percent.toFixed(1)}%)`
        : `Saved: ${summary.total_saved_rub.toFixed(0)} / ${summary.total_target_rub.toFixed(0)} ₽ (${summary.overall_percent.toFixed(1)}%)`;

    document.getElementById("status-right").textContent =
      `ЦБ РФ: 1$ = ${summary.usd_rate.toFixed(2)} ₽ • 1€ = ${summary.eur_rate.toFixed(2)} ₽`;

    // Отрисовка карточек целей
    const list = document.getElementById("goals-list");
    const dict = i18n[currentLang];

    if (goals.length === 0) {
      list.innerHTML = `<p class="muted-note">${dict.emptyGoals}</p>`;
      return;
    }

    list.innerHTML = goals
      .map((g) => {
        const savedRub =
          g.saved_rub + g.saved_usd * summary.usd_rate + g.saved_eur * summary.eur_rate;
        const pct = Math.min(100, (savedRub / g.price_rub) * 100);
        const isDone = g.status === "Completed";

        return `
          <article class="goal-card" data-id="${g.id}">
            <div class="goal-header">
              <span class="goal-title">${g.name}</span>
              ${isDone ? `<span class="badge-done">${dict.completed}</span>` : ""}
              <button class="btn-danger btn-del" data-id="${g.id}">${dict.deleteBtn}</button>
            </div>
            <div class="muted-note">
              ${savedRub.toFixed(0)} ₽ / ${g.price_rub.toFixed(0)} ₽ (${pct.toFixed(1)}%)
              • USD: ${g.saved_usd} • EUR: ${g.saved_eur}
            </div>
            <div class="progress-track">
              <div class="progress-fill ${isDone ? "done" : ""}" style="width: ${pct}%"></div>
            </div>
            <div class="row-inline">
              <input type="number" step="0.01" min="0.01" class="dep-amount" placeholder="${dict.amountPlaceholder}" />
              <select class="dep-curr">
                <option value="RUB">RUB</option>
                <option value="USD">USD</option>
                <option value="EUR">EUR</option>
              </select>
              <button class="btn-primary btn-dep" data-id="${g.id}">${dict.depositBtn}</button>
            </div>
            <div class="row-inline">
              <input type="url" class="url-input" placeholder="${dict.urlPlaceholder}" />
              <button class="btn-secondary btn-url" data-id="${g.id}">${dict.parseUrlBtn}</button>
            </div>
          </article>
        `;
      })
      .join("");
  } catch (err) {
    showToast(String(err), true);
  }
}

window.addEventListener("DOMContentLoaded", () => {
  applyLanguage();
  refreshUI();

  document.getElementById("lang-toggle").addEventListener("click", () => {
    currentLang = currentLang === "ru" ? "en" : "ru";
    applyLanguage();
    refreshUI();
  });

  document.getElementById("add-goal-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const name = document.getElementById("goal-name").value.trim();
    const priceRub = parseFloat(document.getElementById("goal-price").value);
    try {
      const msg = await invoke("add_goal", { name, priceRub });
      showToast(msg);
      e.target.reset();
      await refreshUI();
    } catch (err) {
      showToast(String(err), true);
    }
  });

  document.getElementById("calc-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const monthly = parseFloat(document.getElementById("monthly-input").value);
    try {
      const res = await invoke("calculate_goal", { monthly });
      const warn = res.is_cached_rates
        ? currentLang === "ru"
          ? " ⚠️ Офлайн-кеш"
          : " ⚠️ Offline cache"
        : "";
      const timeStr = res.is_over_ten_years
        ? currentLang === "ru"
          ? "> 10 лет"
          : "> 10 years"
        : `${res.months_needed} ${currentLang === "ru" ? "мес." : "mo."}`;

      document.getElementById("calc-output").textContent =
        currentLang === "ru"
          ? `Остаток: ${res.remaining_rub.toFixed(0)} ₽ • Срок: ${timeStr}${warn}`
          : `Remaining: ${res.remaining_rub.toFixed(0)} ₽ • Time: ${timeStr}${warn}`;

      await refreshUI();
    } catch (err) {
      showToast(String(err), true);
    }
  });

  document.getElementById("goals-list").addEventListener("click", async (e) => {
    const card = e.target.closest(".goal-card");
    if (!card) return;
    const id = card.getAttribute("data-id");

    if (e.target.classList.contains("btn-dep")) {
      const amount = parseFloat(card.querySelector(".dep-amount").value);
      const currency = card.querySelector(".dep-curr").value;
      try {
        const msg = await invoke("deposit_goal", { id, amount, currency });
        showToast(msg);
        await refreshUI();
      } catch (err) {
        showToast(String(err), true);
      }
    }

    if (e.target.classList.contains("btn-url")) {
      const url = card.querySelector(".url-input").value.trim();
      try {
        const msg = await invoke("refresh_goal_price_by_url", { id, url });
        showToast(msg);
        await refreshUI();
      } catch (err) {
        showToast(String(err), true);
      }
    }

    if (e.target.classList.contains("btn-del")) {
      try {
        const msg = await invoke("delete_goal", { id });
        showToast(msg);
        await refreshUI();
      } catch (err) {
        showToast(String(err), true);
      }
    }
  });
});
