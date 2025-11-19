
function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}

const submitNewPass = async (body) => {
  const csrfToken = getCookie("seasurfarama");
  let res = await fetch("/reset-pass-submission", {
    method: "PATCH",
    headers: { "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
    body,
  });

  const jsonBody = await res.json();
  
  window.location = jsonBody.location;
}

window.onload = () => {
  const newPasswordInput = document.getElementById('new-password');
  const confirmPasswordInput = document.getElementById('confirm-password');
  const submitButton = document.getElementById('submit-btn');
  const errConfirm = document.getElementById('err-confirm');

  const passwordRequirements = {
    capital: false,
    lowercase: false,
    number: false,
    specialChar: false,
    length: false
  };

  newPasswordInput.addEventListener('input', validatePassword);
  confirmPasswordInput.addEventListener('input', validatePasswordMatch);

  function validatePassword() {
    const password = newPasswordInput.value;
    
    // Check for capital letter
    passwordRequirements.capital = /[A-Z]/.test(password);
    updateRequirement('capital', passwordRequirements.capital);
    
    // Check for lowercase letter
    passwordRequirements.lowercase = /[a-z]/.test(password);
    updateRequirement('lowercase', passwordRequirements.lowercase);

    // Check for number
    passwordRequirements.number = /\d/.test(password);
    updateRequirement('number', passwordRequirements.number);

    // Check for special character
    passwordRequirements.specialChar = /[!@#$%^&*(),.?":{}|<>]/.test(password);
    updateRequirement('special-char', passwordRequirements.specialChar);

    // Check password length
    passwordRequirements.length = password.length >= 16;
    updateRequirement('length', passwordRequirements.length);

    // Enable submit button only if all conditions are met
    if (areAllRequirementsMet()) {
      submitButton.disabled = false;
      submitButton.innerText = "Reset Password";
      errConfirm.innerText = "Passwords don't match";
    } else {
      submitButton.disabled = true;
      submitButton.innerText = "Provide a strong password";
      errConfirm.innerText = "";
    }
  }

  function updateRequirement(requirement, isValid) {
    const requirementElement = document.getElementById(requirement);
    if (isValid) {
      requirementElement.classList.add('valid');
    } else {
      requirementElement.classList.remove('valid');
    }
  }

  function areAllRequirementsMet() {
    return Object.values(passwordRequirements).every(Boolean);
  }

  function validatePasswordMatch() {
    if (newPasswordInput.value !== confirmPasswordInput.value) {
      confirmPasswordInput.setCustomValidity("Passwords don't match");
      errConfirm.innerText = "Passwords don't match";
    } else {
      confirmPasswordInput.setCustomValidity('');
      errConfirm.innerText = "";
    }
  }

  submitButton.addEventListener('click', (e) => {
    e.preventDefault();
    console.log("Handler Called");

    if (newPasswordInput.value === confirmPasswordInput.value) {
      const userEmail = document.getElementById("reset-email").value;
      const userCode = document.getElementById("reset-code").value;
      const body = JSON.stringify({
        code: userCode,
        email: userEmail,
        password: newPasswordInput.value,
      });

      // Set Loading Spinner on submit button.
      submitButton.innerHTML = `<div id="submit-loader" class="submit-loader-black">
            <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
          </div>`;
      submitNewPass(body);
      // Remove Loading Spinner
      submitButton.innerText = "Reset Password";
    }
  });

  const showPassNew = document.getElementById("show-pass-new");
  const showPassIconNew = document.getElementById("pass-show-ico-new");
  const hidePassIconNew = document.getElementById("pass-hide-ico-new");
  showPassNew.addEventListener("click", () => {
    if (newPasswordInput.type === "password") {
      newPasswordInput.type = "text";
      newPasswordInput.style.setProperty('font-size', '16px', 'important');
      showPassIconNew.style.display = "none";
      hidePassIconNew.style.display = "block";
    } else {
      newPasswordInput.type = "password";
      newPasswordInput.style.setProperty('font-size', '24px', 'important');
      hidePassIconNew.style.display = "none";
      showPassIconNew.style.display = "block";
    }
  });

  const showPassConfirm = document.getElementById("show-pass-confirm");
  const showPassIconConfirm = document.getElementById("pass-show-ico-confirm");
  const hidePassIconConfirm = document.getElementById("pass-hide-ico-confirm");
  showPassConfirm.addEventListener("click", () => {
    if (confirmPasswordInput.type === "password") {
      confirmPasswordInput.type = "text";
      confirmPasswordInput.style.setProperty('font-size', '16px', 'important');
      showPassIconConfirm.style.display = "none";
      hidePassIconConfirm.style.display = "block";
    } else {
      confirmPasswordInput.type = "password";
      confirmPasswordInput.style.setProperty('font-size', '24px', 'important');
      hidePassIconConfirm.style.display = "none";
      showPassIconConfirm.style.display = "block";
    }
  });
};
