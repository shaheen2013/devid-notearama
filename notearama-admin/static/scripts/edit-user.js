window.addEventListener("load", async () => {
  const statesByCountry = await getStates();

  const countries = document.getElementById("country");
  const states = document.getElementById("state");

  if (countries) {
    countries.addEventListener("change", () => {
      countries.blur();

      states.innerHTML = "";
      statesByCountry[countries.value]["states"].forEach((state, idx) => {
        const newOption = document.createElement('option');

        if (idx === 0) {
          newOption.classList.add("c-666");
        }
        newOption.classList.add("profile");
        newOption.value = state;
        newOption.textContent = state;

        states.appendChild(newOption);
      });

      states.removeAttribute("disabled");
    });

    countries.addEventListener("focusout", () => {
      countries.blur();
    });
  }

  if (states) {
    states.addEventListener("change", () => {
      states.blur();
    });
  }


  // Listen for clicks anywhere on the document
  document.addEventListener("click", function (event) {
    // Check if the click happened outside of the select element
    if (!countries.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      countries.blur();  // This will reset the background color
    }

    if (!states.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      states.blur();  // This will reset the background color
    }
  });

  // Buttons
  const editButton = document.getElementById("profile-edit");
  const saveButton = document.getElementById("profile-save");
  const resetButton = document.getElementById("profile-reset");

  // Inputs
  const firstName = document.getElementById("first-name");
  const lastName = document.getElementById("last-name");
  const phone = document.getElementById("phone");
  const mobile = document.getElementById("mobile");
  const city = document.getElementById("city");

  const roleInput = document.getElementById("role");
  const emailInput = document.getElementById("email");
  const emailVerifiedInput = document.getElementById("email-verified");

  // Labels
  const status = document.getElementById("status");

  // Errors
  const errFname = document.getElementById("err-fname");
  const errLname = document.getElementById("err-lname");
  const errPhone = document.getElementById("err-phone");
  const errMobile = document.getElementById("err-mobile");
  const errCountry = document.getElementById("err-country");
  const errState = document.getElementById("err-state");
  const errCity = document.getElementById("err-city");

  const errRole = document.getElementById("err-role");
  const errEmail = document.getElementById("err-email");
  const errEmailVerify = document.getElementById("err-verify");


  const originalValues = {
    firstName: firstName.value,
    lastName: lastName.value,
    phone: phone.value,
    mobile: mobile.value,
    country: countries.value,
    state: states.value,
    city: city.value,
    roleId: roleInput.value,
    email: emailInput.value,
    emailVerified: emailVerifiedInput.value,
  };

  console.log("ORIGINAL: ", originalValues);

  phone.value = formatUSPhone(phone.value);
  mobile.value = formatUSPhone(mobile.value);

  if (editButton) {
    editButton.addEventListener("click", (e) => {
      e.preventDefault();

      // Make form editable.
      toEdit();
    });
  }


  if (resetButton) {
    resetButton.addEventListener("click", (e) => {
      e.preventDefault();

      // Reset form errors
      resetErrors();

      // Reset form to readonly.
      resetEditForm();
    });
  }

  if (saveButton) {
    saveButton.addEventListener("click", async (e) => {
      e.preventDefault();

      const reqBody = setRequestBody();

      if (reqBody.isErrors) {
        setErrors(reqBody);
      } else {
        if (Object.keys(reqBody).length > 0) {
          // send request
          resetErrors();
          // Disable peripheral buttons
          resetButton.setAttribute("disabled", "true");
          saveButton.setAttribute("disabled", "true");

          // Set Loading Spinner on submit button.
          saveButton.innerHTML = `<div id="submit-loader" class="submit-loader-green">
            <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
          </div>`;
          sendEditUser(reqBody);

          saveButton.innerText = "Save";
          resetButton.removeAttribute("disabled");
          saveButton.removeAttribute("disabled");
        }
      }
    });
  }





  // FUNCTIONS

  // For user deletion.
  const deleteConfirmationModal = document.getElementById("confirmation-modal");
  const deleteUserOpenModal = document.getElementById("open-user-delete");
  const submitUserDeletion = document.getElementById("submit-deletion");
  const cancelUserDeletion = document.getElementById("cancel-deletion");

  const errUserDelete = document.getElementById("err-user-delete");

  if (deleteUserOpenModal) {
    deleteUserOpenModal.addEventListener("click", (e) => {
      e.preventDefault();

      deleteConfirmationModal.classList.remove("none");
    });
  }


  if (cancelUserDeletion) {
    cancelUserDeletion.addEventListener("click", (e) => {
      e.preventDefault();

      deleteConfirmationModal.classList.add("none");
    });
  }

  if (submitUserDeletion) {
    submitUserDeletion.addEventListener("click", async (e) => {
      e.preventDefault();

      const res = await submitDeleteUser();
    });
  }

  const submitDeleteUser = async () => {
    const segments = window.location.pathname.split('/'); // segments = ["", "admins", "profile", "1"]
    const uuid = segments[3];
    const csrfToken = getCookie("seasurfarama");
    const res = await fetch(`/users/delete/${uuid}`, {
      method: "POST",
      headers: { "SEASURF": csrfToken, "X-Notearama-Fetch": "true" }
    });

    if (res.ok) {
      const body = await res.json();
      window.location = body.location;
    } else {
      const contentType = res.headers.get('Content-Type');
      if (contentType && contentType.includes('application/json')) {
        // If it's JSON, parse it
        let body = await res.json();
        errUserDelete.textContent = body.error;
      } else if (contentType && contentType.includes('text/')) {
        window.location = "/errors/500";
      }
    }
  }

  // For user edit
  const resetEditForm = () => {
      saveButton.setAttribute("disabled", "true");
      saveButton.classList.add("hidden");
      saveButton.style.opacity = 0;
      resetButton.setAttribute("disabled", "true");
      resetButton.classList.add("hidden");
      resetButton.style.opacity = 0;


      firstName.value = originalValues.firstName;
      lastName.value = originalValues.lastName;
      phone.value = formatUSPhone(originalValues.phone);
      mobile.value = formatUSPhone(originalValues.mobile);
      countries.value = originalValues.country;

      roleInput.value = originalValues.roleId;
      emailInput.value = originalValues.email;
      emailVerifiedInput.value = originalValues.emailVerified;

      states.innerHTML = "";

      if (statesByCountry[countries.value]) {
        statesByCountry[countries.value]["states"].forEach((state, idx) => {
          const newOption = document.createElement('option');

          if (idx === 0) {
            newOption.classList.add("c-666");
          }
          if (state === originalValues.state) {
            newOption.setAttribute("selected", "true");
            states.value = state;
          }
          newOption.classList.add("profile");
          newOption.value = state;
          newOption.textContent = state;

          states.appendChild(newOption);
        });
      } else {
        const newOption = document.createElement('option');
        newOption.classList.add("profile");
        newOption.textContent = "--Please choose a country first--";
        states.appendChild(newOption);
      }

      states.setAttribute("disabled", "true");
      countries.setAttribute("disabled", "true");

      emailInput.setAttribute("readonly", "true");
      roleInput.setAttribute("disabled", "true");
      emailVerifiedInput.setAttribute("disabled", "true");

      city.value = originalValues.city;

      // Reset form errors
      resetErrors();

      // Re-apply attributes
      firstName.setAttribute("readonly", "true");
      lastName.setAttribute("readonly", "true");
      phone.setAttribute("readonly", "true");
      mobile.setAttribute("readonly", "true");
      city.setAttribute("readonly", "true");

      editButton.classList.remove("editing");
      editButton.classList.remove("failure");
      editButton.innerText = "Edit profile";
      editButton.removeAttribute("disabled");
      status.classList.add("hidden");
  }

  const setRequestBody = () => {
    const body = {};
    const errors = {};
    errors.isErrors = false;

    if (roleInput.value !== originalValues.roleId) {
      if (roleInput.value === "1") {
        body.role_id = parseInt(roleInput.value, 10);
      } else if (roleInput.value === "2") {
        body.role_id = parseInt(roleInput.value, 10);
      } else if (roleInput.value === "3") {
        body.role_id = parseInt(roleInput.value, 10);
      } else {
        errors.roleId = "user type is invalid.";
      }
    }

    if (emailInput.value !== originalValues.email) {
      if (evalEmailSubmit(emailInput.value)) {
        body.email = emailInput.value;
      } else {
        errors.email = "email is invalid.";
      }
    }

    if (emailVerifiedInput.value !== originalValues.emailVerified) {
      if (emailVerifiedInput.value === "1") {
        body.email_verified = false;
      } else if (emailVerifiedInput.value === "2") {
        body.email_verified = true;
      } else {
        errors.emailVerified = "email verified is invalid.";
      }
    }

    if (firstName.value !== originalValues.firstName) {
      if (firstName.value.length <= 96) {
        body.first_name = firstName.value;
      } else {
        errors.firstName = "first name must have a maximum of 96 characters.";
      }
    }

    if (lastName.value !== originalValues.lastName) {
      if (lastName.value.length <= 96) {
        body.first_name = lastName.value;
      } else {
        errors.lastName = "last name must have a maximum of 96 characters.";
      }
    }

    if (stripNonNumeric(phone.value) !== originalValues.phone) {
      if (validatePhone(phone.value)) {
        body.phone = phone.value;
      } else {
        errors.phone = "phone number is invalid.";
      }
    }

    if (stripNonNumeric(mobile.value) !== originalValues.mobile) {
      if (validatePhone(mobile.value)) {
        body.mobile = mobile.value;
      } else {
        errors.mobile = "mobile number is invalid.";
      }
    }
    
    if (countries.value !== originalValues.country) {
      body.country = countries.value;
    }

    if (states.value !== originalValues.state) {
      body.state = states.value;
    }

    if (city.value !== originalValues.city) {
      if (city.value.length <= 96) {
        body.city = city.value;
      } else {
        errors.city = "city must have a maximum of 96 characters.";
      }
    }

    if (Object.entries(errors).length > 1) {
      errors.isErrors = true;
      return errors;
    } else {
      return body;
    }
  }

  const setErrors = (errors) => {
    if (errors.roleId) {
      errRole.innerText = errors.roleId;
    }
    if (errors.emailVerified) {
      errEmailVerify.innerText = errors.emailVerified;
    }
    if (errors.email) {
      errEmail.innerText = errors.email;
    }
    if (errors.firstName) {
      errFname.innerText = errors.firstName;
    }
    if (errors.lastName) {
      errLname.innerText = errors.lastName;
    }
    if (errors.phone) {
      errPhone.innerText = errors.phone;
    }
    if (errors.mobile) {
      errMobile.innerText = errors.mobile;
    }
    if (errors.country) {
      errCountry.innerText = errors.country;
    }
    if (errors.state) {
      errState.innerText = errors.state;
    }
    if (errors.city) {
      errCity.innerText = errors.city;
    }
  }

  const toEdit = () => {
    editButton.innerText = "Pending";
    editButton.setAttribute("disabled", "true");
    editButton.classList.add("editing");
    status.classList.remove("hidden");

    firstName.removeAttribute("readonly");
    lastName.removeAttribute("readonly");
    phone.removeAttribute("readonly");
    mobile.removeAttribute("readonly");
    city.removeAttribute("readonly");

    countries.removeAttribute("disabled");
    states.removeAttribute("disabled");

    emailInput.removeAttribute("readonly");
    roleInput.removeAttribute("disabled");
    emailVerifiedInput.removeAttribute("disabled");


    saveButton.removeAttribute("disabled");
    resetButton.removeAttribute("disabled");
    saveButton.classList.remove("hidden");
    resetButton.classList.remove("hidden");
    saveButton.style.opacity = 1;
    resetButton.style.opacity = 1;
  }

  const resetErrors = () => {
    errRole.innerText = "";
    errEmailVerify.innerText = "";
    errEmail.innerText = "";
    errFname.innerText = "";
    errLname.innerText = "";
    errPhone.innerText = "";
    errMobile.innerText = "";
    errCountry.innerText = "";
    errState.innerText = "";
    errCity.innerText = "";
  }

  const sendEditUser = async (body) => {
    const toSend = JSON.stringify(body);
    const segments = window.location.pathname.split('/'); // segments = ["", "admins", "profile", "1"]
    const uuid = segments[3];
    const csrfToken = getCookie("seasurfarama");
    const res = await fetch(`/users/edit/${uuid}`, {
      method: "POST",
      headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
      body: toSend,
    });


    if (res.ok) {
      const json_res = await res.json();
      window.location = json_res.location;
    } else {
      const contentType = res.headers.get('Content-Type');
      if (contentType && contentType.includes('application/json')) {
        // If it's JSON, parse it
        let body = await res.json();
        setErrors(body);
      } else if (contentType && contentType.includes('text/')) {
        window.location = "/errors/500";
      }
    }
  }
})

function stripNonNumeric(input) {
  if (!input) {
    return "";
  }
  // Replace all non-numeric characters with an empty string
  return input.replace(/\D/g, '');
}

function validatePhone(input) {
    if (!input) {
      return false;
    }

    // Check if length is greater than 15
    if (input.length > 15) {
        return false;
    }

    // Check if the string contains only numeric characters using regex
    const regex = /^[0-9]+$/;
    return regex.test(input);
}

function validateAlphabeticNoSpace(input, len) {
    // Check if length is greater than 64
    if (!input) {
      return true;
    }
    if (input.length > len) {
        return false;
    }

    // Check if the string contains only alphabetic characters using regex
    const regex = /^[A-Za-z]+$/;
    return regex.test(input);
}

function validateAlphabeticWSpace(input, len) {
    // Check if length is greater than 64
    if (!input) {
      return true;
    }
    if (input.length > len) {
        return false;
    }

    // Check if the string contains only alphabetic characters using regex
    const regex = /^[A-Za-z\s]+$/;
    return regex.test(input);
}

function formatUSPhone(number) {
  if (number) {
    if (number.length === 10) {
      const output = ['('];

      for (let i=0; i < number.length; i++) {
        if (i === 2) {
          output.push(...[number[i], ')', ' ']);
        } else if (i === 5) {
          output.push(...[number[i], '-']);
        } else {
          output.push(number[i]);
        }
      }
      return output.join('');
    }
    return number;
  }
  return number;
}

function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}

const getStates = async () => {
  const res = await fetch("/static/json/countries-states-obj.min.json", {
    method: "GET",
    headers: { "Accept-Encoding": "gzip, br", "X-Notearama-Fetch": "true" },
  });

  if (res.ok) {
    const jsonObj = await res.json();
    return jsonObj;
  }
}

const evalEmailSubmit = (userInput) => {
  if (userInput.length === 0) return false;

  // Indexes
  let i = 0;
  let charCount = 0;
  let atIdx;
  let periodIdx;

  // Booleans
  let hasAt = false;

  // Iterate until @ symbol if it exists
  for (; i < userInput.length; i++) {
    // Ensure a valid first character for the local portion.
    if (i === 0 && validFirstChar(userInput[i])) {
      return false;
    }

    // Ensure no period immediately precedes the @
    if (userInput[i] === '.') {
      if (userInput[i+1] === '@') {
        return false;
      }
    }

    // Ensure there is no period immediately after the @
    if (userInput[i] === '@') {
      if (userInput[i+1] === '.') {
        return false;
      }
      hasAt = true;
      atIdx = i;
      i++;
      break;
    }

    charCount++;
  }

  // Check if @ is present.
  if (!hasAt) {
    // If no @
    return false;
  }

  // Validate local portion of email
  if (!validLocal(userInput.slice(0, i-1))) { // Subtract 1 as to not include the @
    return false;
  }

  charCount = 0;

  for (; i < userInput.length; i++) {
    if (userInput[i] === '.') {
      periodIdx = i;
      i++;
      break;
    }
    charCount++;
  }

  if (periodIdx === undefined) {
    return false;
  } else {
    if (!userInput[i]) {
      return false;
    }
  }

  if (userInput.length > 320) return false;

  return true;
}

const validFirstChar = (c) => {
  return /^[\.!@#$%&'\)\(\*\+,:;=><?\^]+$/.test(c);
}

const validLocal = (val) => {
  return /^[a-zA-Z0-9._-]+$/.test(val);
}