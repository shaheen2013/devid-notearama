function enableSubmit() {
  const submitButton = document.getElementById("forgot-submit");

  // Enable the submit button by removing the 'disabled' attribute
  submitButton.removeAttribute('disabled');
  submitButton.classList.add("forgot-enabled");
}

function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}

window.onload = () => {
  const submitButton = document.getElementById("forgot-submit");
  const emailInput = document.getElementById("email");
  const emailErrs = document.getElementById("err-email");

  submitButton.addEventListener("click", async (e) => {
    e.preventDefault();
    console.log("IN SUBMIT HANDLER: ", emailInput.value.length);

    if (emailInput.value.length > 5) {
      const body = JSON.stringify({ email: emailInput.value });
      const csrfToken = getCookie("seasurfarama");

      // Set Loading Spinner on submit button.
      submitButton.innerHTML = `<div id="submit-loader" class="submit-loader-black">
            <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
          </div>`;
        
      const res = await fetch("/send-reset", {
        method: "POST",
        headers: { "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
        body,
      });

      if (res.ok) {
        let body = await res.json();

        if (body.location) {
          window.location = body.location;
        } else {
          window.location = "/";
        }
      } else {
        window.location = "/";
      }

    } else {
      emailErrs.innerText = "Please enter your email";
    }
  });

  emailInput.addEventListener("input", () => {
    emailErrs.innerText = "";
  });
}