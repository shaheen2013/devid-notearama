function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}

const submitNotebooks = async (notebooks) => {
  const csrfToken = getCookie("seasurfarama");
  const res = await fetch("/evernote/submissions", {
    method: "POST",
    headers: { "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
    body: JSON.stringify(notebooks)
  });

  if (res.ok) {
    const body = await res.json();
    window.location = body.location;
  } else {
    window.location = "/errors/500";
  }
}





window.addEventListener("load", () => {
  const submitNotebookButton = document.getElementById("submit-oauth");
  const modalOauth = document.getElementById("oauth-options");

  const notebooksList = document.querySelectorAll(".submissions-list");
  const remaining = document.getElementById("remaining");

  let remainingOriginal = 0;
  if (remaining) {
    remainingOriginal = parseInt(remaining.innerText, 10);
  }

  const sendSubmissions = document.getElementById("submit-notebooks");
  const closeMenu = document.getElementById("close-menu");

  const notebooksToSend = {};


  if (notebooksList) {
    notebooksList.forEach(item => {
      item.addEventListener('mousedown', (e) => {
        console.log("TO SEND: ", notebooksToSend);
        if (e.target.classList.contains('selected')) {
          const current = parseInt(remaining.innerText, 10);
          const currentIncremented = current + 1;
          if ((currentIncremented) <= remainingOriginal && (currentIncremented) >= 0) {
            delete notebooksToSend[e.target.dataset.guid];
            remaining.innerText = currentIncremented;
            e.target.classList.remove('selected');
          }
        } else {
          const current = parseInt(remaining.innerText, 10);
          const currentDecremented = current - 1;
          if ((currentDecremented) >= 0 && (currentDecremented) <= remainingOriginal) {
            notebooksToSend[e.target.dataset.guid] = {
              guid: e.target.dataset.guid,
              name: e.target.innerText,
              platform_created: parseInt(e.target.dataset.created, 10),
              platform_updated: parseInt(e.target.dataset.updated, 10),
            };
            remaining.innerText = currentDecremented;
            e.target.classList.add('selected');
          }
        }
      });
    });
  }

  if (submitNotebookButton) {
    submitNotebookButton.addEventListener("click", () => {
      modalOauth.classList.remove("none");
    });
  }

  if (sendSubmissions) {
    sendSubmissions.addEventListener("click", async (e) => {
      e.preventDefault();

      const sendArray = [];
      for (const [guid, notebook] of Object.entries(notebooksToSend)) {
        sendArray.push(notebook);
      }

      // Change the button to a loading spinner.
      sendSubmissions.innerHTML = `<div id="submit-loader" class="submit-loader-black">
            <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
          </div>`;

      // Send request
      const res = await submitNotebooks(sendArray);

      // Reset button content (unlikely)
      sendSubmissions.innerText = "Submit";
    });
  }

  if (closeMenu) {
    closeMenu.addEventListener("click", (e) => {
      e.preventDefault();

      const menu = document.getElementById("notebooks-list");
      menu.classList.add("none");
    });
  }

  document.addEventListener("click", (e) => {
    if (!modalOauth.contains(e.target) && e.target !== submitNotebookButton) {
      modalOauth.classList.add("none");
    }
  });
});

